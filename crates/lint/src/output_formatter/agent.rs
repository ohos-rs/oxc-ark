// Derived from ohos-rs/oxc 230deff13c3d0baddb9560ba895ee2b6a3fc4b7e (MIT).
// Copyright (c) Oxc project contributors.

use std::{borrow::Cow, fmt::Write};

use oxc_diagnostics::{
    Error, Severity,
    reporter::{DiagnosticReporter, DiagnosticResult, Info},
};

use crate::output_formatter::InternalFormatter;
use oxc_linter::table::RuleTable;
use rustc_hash::FxHashSet;

#[derive(Debug, Default)]
pub struct AgentOutputFormatter;

impl InternalFormatter for AgentOutputFormatter {
    fn all_rules(&self, enabled_rules: FxHashSet<(&str, &str)>) -> Option<String> {
        let table = RuleTable::default();
        let total = table.total;
        let enabled_count = enabled_rules.len();

        let mut output = String::new();
        let _ = writeln!(output, "## Rules ({total} total, {enabled_count} enabled)");

        for section in &table.sections {
            let _ = writeln!(output, "## {}", section.category);
            for row in &section.rows {
                let enabled = if enabled_rules.contains(&(row.plugin.as_str(), row.name)) {
                    "✅"
                } else {
                    ""
                };
                let _ = writeln!(output, "{enabled} {} {}", row.plugin, row.name);
            }
        }

        Some(output)
    }

    fn get_diagnostic_reporter(&self) -> Box<dyn DiagnosticReporter> {
        Box::new(AgentReporter)
    }
}

/// Agent-friendly reporter: one line per diagnostic, no source excerpts, no summary.
#[derive(Default)]
struct AgentReporter;

impl DiagnosticReporter for AgentReporter {
    fn finish(&mut self, _result: &DiagnosticResult) -> Option<String> {
        None
    }

    fn supports_minified_file_fallback(&self) -> bool {
        false
    }

    fn render_error(&mut self, error: Error) -> Option<String> {
        Some(format_agent(&error, Info::new(&error)))
    }

    fn render_errors(&mut self, errors: Vec<Error>, emit: &mut dyn FnMut(&str)) {
        for (error, info) in errors.iter().zip(Info::from_diagnostics(&errors)) {
            emit(&format_agent(error, info));
        }
    }
}

fn format_agent(diagnostic: &Error, info: Info) -> String {
    let Info {
        start,
        filename,
        message: info_message,
        rule_id,
        ..
    } = info;
    let filename = if filename.is_empty() {
        diagnostic
            .source_code()
            .and_then(|source| source.name())
            .map_or_else(|| "<unknown>".to_string(), ToString::to_string)
    } else {
        filename
    };
    let severity = match diagnostic.severity() {
        Some(Severity::Warning) => "warning",
        Some(Severity::Advice) => "advice",
        _ => "error",
    };
    let rule = rule_id.map_or_else(String::new, |rule_id| format!(" {rule_id}"));
    // `Info` only fills in the message when the diagnostic has a resolvable label.
    let rendered_message = if info_message.is_empty() {
        diagnostic.to_string()
    } else {
        info_message
    };
    let message = compact_message(&rendered_message);
    let help = diagnostic
        .help()
        .map(|help| format!(" help: {}", compact_message(&help)))
        .unwrap_or_default();
    let location = if start.line == 0 {
        String::new()
    } else {
        format!(":{}:{}", start.line, start.column)
    };

    format!("{filename}{location}: {severity}{rule}: {message}{help}\n")
}

/// Collapse whitespace runs to single spaces and trim. Borrows when already compact,
/// which is the case for nearly every rule message.
fn compact_message(message: &str) -> Cow<'_, str> {
    if is_already_compact(message) {
        return Cow::Borrowed(message);
    }

    let mut compact = String::with_capacity(message.len());
    for word in message.split_whitespace() {
        if !compact.is_empty() {
            compact.push(' ');
        }
        compact.push_str(word);
    }
    Cow::Owned(compact)
}

/// True when every whitespace run is already a single space and there is none at either end.
fn is_already_compact(message: &str) -> bool {
    let mut after_space = true;
    for c in message.chars() {
        if c.is_whitespace() {
            if c != ' ' || after_space {
                return false;
            }
            after_space = true;
        } else {
            after_space = false;
        }
    }
    !after_space
}
