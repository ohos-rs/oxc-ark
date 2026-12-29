use ::format::core::oxfmtrc::{
    ArrowParensConfig, EndOfLineConfig, ObjectWrapConfig, OperatorPositionConfig,
    TrailingCommaConfig,
};
use owo_colors::OwoColorize;
use std::{ffi::OsStr, ffi::OsString};

use crate::cli::cli_run;

mod cli;
mod format;
mod lint_cmd;

#[derive(Debug, Clone)]
pub(crate) struct FormatArgs {
    pub lsp: bool,
    pub lang: Option<oxc_span::ExplicitLanguage>,
    pub config: Option<std::path::PathBuf>,
    file: Vec<String>,
    thread: usize,
    excludes: Vec<String>,
    ignore_path: Vec<std::path::PathBuf>,
    with_node_modules: bool,
    // FormatOptions fields (excluding quote_properties)
    pub indent_style: Option<oxc_formatter_core::IndentStyle>,
    pub indent_width: Option<oxc_formatter_core::IndentWidth>,
    pub line_ending: Option<EndOfLineConfig>,
    pub line_width: Option<oxc_formatter_core::LineWidth>,
    pub quote_style: Option<oxc_formatter::QuoteStyle>,
    pub jsx_quote_style: Option<oxc_formatter::QuoteStyle>,
    pub trailing_commas: Option<TrailingCommaConfig>,
    pub semicolons: Option<bool>,
    pub arrow_parentheses: Option<ArrowParensConfig>,
    pub bracket_spacing: Option<oxc_formatter::BracketSpacing>,
    pub bracket_same_line: Option<bool>,
    pub attribute_position: Option<bool>,
    pub expand: Option<ObjectWrapConfig>,
    pub experimental_operator_position: Option<OperatorPositionConfig>,
    pub experimental_ternaries: Option<bool>,
    pub embedded_language_formatting: Option<String>,
    pub experimental_sort_imports: Option<serde_json::Value>,
}

#[derive(Debug, Clone)]
pub(crate) enum Options {
    Format(FormatArgs),
    Lint(Vec<OsString>),
}

fn main() {
    let mut raw_args = std::env::args_os();
    let _bin = raw_args.next();
    if raw_args.next().is_some_and(|arg| arg == OsStr::new("lint")) {
        let success = lint_cmd::lint(std::env::args_os().skip(2).collect());
        if !success {
            std::process::exit(1);
        }
        return;
    }

    let parser = cli_run()
        .descr(cli::Info())
        .version(env!("CARGO_PKG_VERSION"));

    let ret = parser.fallback_to_usage().run();

    let run_ret: Result<(), Box<dyn std::error::Error>> = match ret {
        Options::Format(args) => {
            if args.lsp {
                format::run_lsp(args.lang)
            } else {
                format::format(args)
            }
        }
        Options::Lint(args) => {
            if lint_cmd::lint(args) {
                Ok(())
            } else {
                Err(Box::new(std::io::Error::other("lint failed")) as Box<dyn std::error::Error>)
            }
        }
    };
    if let Err(e) = run_ret {
        println!("{:?}", e.red());
        std::process::exit(-1);
    }
}
