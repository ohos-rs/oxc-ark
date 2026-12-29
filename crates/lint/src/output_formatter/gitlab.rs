// Derived from ohos-rs/oxc 230deff13c3d0baddb9560ba895ee2b6a3fc4b7e (MIT).
// Copyright (c) Oxc project contributors.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};

#[cfg(windows)]
use cow_utils::CowUtils;

use serde::Serialize;

use oxc_diagnostics::{
    Error, Severity,
    reporter::{DiagnosticReporter, DiagnosticResult, Info},
};

use crate::output_formatter::InternalFormatter;

#[derive(Debug, Default)]
pub struct GitlabOutputFormatter;

#[derive(Debug, Serialize)]
struct GitlabErrorLocationLinesJson {
    begin: usize,
    end: usize,
}

#[derive(Debug, Serialize)]
struct GitlabErrorLocationJson {
    path: String,
    lines: GitlabErrorLocationLinesJson,
}

#[derive(Debug, Serialize)]
struct GitlabErrorJson {
    description: String,
    check_name: String,
    fingerprint: String,
    severity: String,
    location: GitlabErrorLocationJson,
}

impl InternalFormatter for GitlabOutputFormatter {
    fn get_diagnostic_reporter(&self) -> Box<dyn DiagnosticReporter> {
        Box::new(GitlabReporter::default())
    }
}

/// Find the git repository root by walking up from the current directory.
/// Returns `None` if no `.git` directory is found.
fn find_git_root() -> Option<PathBuf> {
    let cwd = std::env::current_dir().ok()?;
    find_git_root_from(&cwd)
}

/// Find the git repository root by walking up from the given path.
fn find_git_root_from(start: &Path) -> Option<PathBuf> {
    let mut current = start.to_path_buf();
    loop {
        if current.join(".git").exists() {
            return Some(current);
        }
        if !current.pop() {
            return None;
        }
    }
}

/// Get the path prefix from CWD to the git repository root.
/// This prefix should be prepended to CWD-relative paths to make them repo-relative.
///
/// For example, if git root is `/repo` and CWD is `/repo/packages/foo`,
/// this returns `Some("packages/foo")`.
fn get_repo_path_prefix() -> Option<PathBuf> {
    let cwd = std::env::current_dir().ok()?;
    let git_root = find_git_root()?;

    // Get the relative path from git root to CWD
    let relative = cwd.strip_prefix(&git_root).ok()?;
    if relative.as_os_str().is_empty() {
        return None;
    }

    Some(relative.to_path_buf())
}

/// Renders reports as a Gitlab Code Quality Report
///
/// <https://docs.gitlab.com/ci/testing/code_quality/#code-quality-report-format>
///
/// Note that, due to syntactic restrictions of JSON arrays, this reporter waits until all
/// diagnostics have been reported before writing them to the output stream.
struct GitlabReporter {
    diagnostics: Vec<Error>,
    /// Path prefix to prepend to CWD-relative paths to make them repo-relative.
    /// `None` if CWD is the git root or if we're not in a git repository.
    repo_path_prefix: Option<PathBuf>,
}

impl GitlabReporter {
    fn default() -> Self {
        Self {
            diagnostics: Vec::new(),
            repo_path_prefix: get_repo_path_prefix(),
        }
    }
}

impl DiagnosticReporter for GitlabReporter {
    fn finish(&mut self, _: &DiagnosticResult) -> Option<String> {
        Some(format_gitlab(
            &mut self.diagnostics,
            self.repo_path_prefix.as_deref(),
        ))
    }

    fn render_error(&mut self, error: Error) -> Option<String> {
        self.diagnostics.push(error);
        None
    }
}

fn format_gitlab(diagnostics: &mut Vec<Error>, repo_path_prefix: Option<&Path>) -> String {
    let errors = Info::from_diagnostics(diagnostics).map(|info| {
        let Info {
            start,
            end,
            filename,
            message,
            severity,
            rule_id,
        } = info;
        let severity = match severity {
            Severity::Error => "critical".to_string(),
            Severity::Warning => "major".to_string(),
            Severity::Advice => "minor".to_string(),
        };

        let fingerprint = {
            let mut hasher = DefaultHasher::new();
            start.line.hash(&mut hasher);
            start.column.hash(&mut hasher);
            end.line.hash(&mut hasher);
            end.column.hash(&mut hasher);
            filename.hash(&mut hasher);
            rule_id.hash(&mut hasher);
            message.hash(&mut hasher);
            severity.hash(&mut hasher);

            format!("{:x}", hasher.finish())
        };

        GitlabErrorJson {
            description: message,
            check_name: rule_id.unwrap_or_default(),
            location: GitlabErrorLocationJson {
                // GitLab expects file paths to be relative to the repository
                // root, so adjust accordingly.
                path: match repo_path_prefix {
                    Some(prefix) => {
                        // only do the path swap on Windows
                        #[cfg(windows)]
                        {
                            let combined = prefix.join(&filename);
                            combined
                                .to_string_lossy()
                                .cow_replace('\\', "/")
                                .into_owned()
                        }
                        #[cfg(not(windows))]
                        {
                            prefix.join(&filename).to_string_lossy().to_string()
                        }
                    }
                    None => filename,
                },
                lines: GitlabErrorLocationLinesJson {
                    begin: start.line,
                    end: end.line,
                },
            },
            fingerprint,
            severity,
        }
    });

    let errors = errors.collect::<Vec<_>>();
    diagnostics.clear();
    serde_json::to_string_pretty(&errors).expect("Failed to serialize")
}

#[cfg(test)]
mod test {
    use oxc_diagnostics::{Error, NamedSource, OxcDiagnostic};
    use oxc_span::Span;

    use super::format_gitlab;

    #[test]
    fn format_gitlab_unique_fingerprints() {
        let source = "foo(null, null);";
        let diagnostic = |rule_name: &'static str, span: Span| -> Error {
            OxcDiagnostic::warn("Do not use `null` literals")
                .with_error_code("unicorn", rule_name)
                .with_label(span)
                .with_source_code(NamedSource::new("example.ts", source))
        };

        let mut diagnostics: Vec<Error> = vec![
            diagnostic("no-null", Span::new(4, 8)),
            diagnostic("no-null", Span::new(10, 14)),
            diagnostic("other-rule", Span::new(10, 14)),
        ];

        let result = format_gitlab(&mut diagnostics, None);
        let json: serde_json::Value = serde_json::from_str(&result).unwrap();
        let fingerprints = json
            .as_array()
            .unwrap()
            .iter()
            .map(|value| value["fingerprint"].as_str().unwrap())
            .collect::<Vec<_>>();

        assert_eq!(fingerprints.len(), 3);
        assert_ne!(fingerprints[0], fingerprints[1]);
        assert_ne!(fingerprints[1], fingerprints[2]);
    }
}
