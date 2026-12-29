use bpaf::{Parser, construct, long, positional};
use format::core::oxfmtrc::{ArrowParensConfig, ObjectWrapConfig};
use std::{path::PathBuf, str::FromStr};

fn parse_quote_style(value: String) -> Result<oxc_formatter::QuoteStyle, String> {
    match value.as_str() {
        "double" => Ok(oxc_formatter::QuoteStyle::Double),
        "single" => Ok(oxc_formatter::QuoteStyle::Single),
        _ => Err("Value must be 'double' or 'single'".to_string()),
    }
}

fn parse_bracket_spacing(value: String) -> Result<oxc_formatter::BracketSpacing, String> {
    bool::from_str(&value)
        .map(oxc_formatter::BracketSpacing::from)
        .map_err(|_| "Value must be 'true' or 'false'".to_string())
}

pub fn cli_format() -> impl Parser<crate::Options> {
    let lsp = long("lsp")
        .help("Start language server protocol (LSP) server")
        .switch();

    let config = long("config")
        .argument::<String>("PATH")
        .help("Path to .oxfmtrc config file (default: search upward for .oxfmtrc.json / .oxfmtrc.jsonc)")
        .parse(|s| Ok::<PathBuf, String>(PathBuf::from(s)))
        .optional();

    let lang = long("lang")
        .argument::<String>("LANG")
        .help("Explicit language for .ets files. Supported: ets-static")
        .parse(|value| oxc_span::ExplicitLanguage::from_str(&value))
        .optional();

    let file = positional("input")
        .help("Input regex to select files.")
        .many();

    let thread = long("thread")
        .short('t')
        .argument("THREAD")
        .help("Thread count for parallel formatting.")
        .fallback(1);

    let excludes = long("exclude")
        .argument("PATTERN")
        .help("Exclude files or directories. Equivalent to an oxfmt !PATTERN input.")
        .many()
        .fallback(vec![]);

    let ignore_path = long("ignore-path")
        .argument::<String>("PATH")
        .help("Path to ignore file(s). Can be specified multiple times.")
        .parse(|s| Ok::<PathBuf, String>(PathBuf::from(s)))
        .many();

    let with_node_modules = long("with-node-modules")
        .help("Format code in node_modules and oh_modules directories.")
        .switch();

    // FormatOptions parameters
    let indent_style = long("indent-style")
        .argument::<String>("STYLE")
        .help("The indent style. Values: tab, space")
        .parse(|s| match s.as_str() {
            "tab" => Ok(oxc_formatter_core::IndentStyle::Tab),
            "space" => Ok(oxc_formatter_core::IndentStyle::Space),
            _ => Err("Expected tab or space"),
        })
        .optional();

    let indent_width = long("indent-width")
        .argument::<String>("WIDTH")
        .help("The indent width (0-24)")
        .parse(|s| {
            s.parse::<u8>()
                .map_err(|err| err.to_string())
                .and_then(|n| {
                    oxc_formatter_core::IndentWidth::try_from(n).map_err(|err| err.to_string())
                })
        })
        .optional();

    let line_ending = long("line-ending")
        .argument::<String>("ENDING")
        .help("The type of line ending. Values: lf, crlf, cr")
        .parse(|s| serde_json::from_value(serde_json::Value::String(s)))
        .optional();

    let line_width = long("line-width")
        .argument::<String>("WIDTH")
        .help("The max width of a line (1-320)")
        .parse(|s| {
            s.parse::<u16>()
                .map_err(|err| err.to_string())
                .and_then(|n| {
                    oxc_formatter_core::LineWidth::try_from(n).map_err(|err| err.to_string())
                })
        })
        .optional();

    let quote_style = long("quote-style")
        .argument::<String>("STYLE")
        .help("The style for quotes. Values: double, single")
        .parse(parse_quote_style)
        .optional();

    let jsx_quote_style = long("jsx-quote-style")
        .argument::<String>("STYLE")
        .help("The style for JSX quotes. Values: double, single")
        .parse(parse_quote_style)
        .optional();

    let trailing_commas = long("trailing-commas")
        .argument::<String>("VALUE")
        .help("Print trailing commas. Values: all, es5, none")
        .parse(|s| serde_json::from_value(serde_json::Value::String(s)))
        .optional();

    let semicolons = long("semicolons")
        .argument::<String>("VALUE")
        .help("Print semicolons. Values: always, as-needed")
        .parse(|s| match s.as_str() {
            "always" => Ok(true),
            "as-needed" => Ok(false),
            _ => Err("Expected always or as-needed"),
        })
        .optional();

    let arrow_parentheses = long("arrow-parentheses")
        .argument::<String>("VALUE")
        .help("Add parentheses to arrow functions. Values: always, as-needed")
        .parse(|s| match s.as_str() {
            "always" => Ok(ArrowParensConfig::Always),
            "as-needed" => Ok(ArrowParensConfig::Avoid),
            _ => Err("Expected always or as-needed"),
        })
        .optional();

    let bracket_spacing = long("bracket-spacing")
        .argument::<String>("VALUE")
        .help("Insert spaces around brackets in object literals. Values: true, false")
        .parse(parse_bracket_spacing)
        .optional();

    let bracket_same_line = long("bracket-same-line")
        .argument::<String>("VALUE")
        .help("Hug closing bracket of multiline HTML/JSX tags. Values: true, false")
        .parse(|s| bool::from_str(&s))
        .optional();

    let attribute_position = long("attribute-position")
        .argument::<String>("VALUE")
        .help("Attribute position style. Values: auto, multiline")
        .parse(|s| match s.as_str() {
            "auto" => Ok(false),
            "multiline" => Ok(true),
            _ => Err("Expected auto or multiline"),
        })
        .optional();

    let expand = long("expand")
        .argument::<String>("VALUE")
        .help("Expand object and array literals. Values: auto, always, never")
        .parse(|s| match s.as_str() {
            "auto" => Ok(ObjectWrapConfig::Preserve),
            "always" | "never" => Ok(ObjectWrapConfig::Collapse),
            _ => Err("Expected auto, always or never"),
        })
        .optional();

    let experimental_operator_position = long("experimental-operator-position")
        .argument::<String>("VALUE")
        .help("Operator position in binary expressions. Values: start, end")
        .parse(|s| serde_json::from_value(serde_json::Value::String(s)))
        .optional();

    let experimental_ternaries = long("experimental-ternaries")
        .argument::<String>("VALUE")
        .help("Use curious ternaries. Values: true, false")
        .parse(|s| bool::from_str(&s).map_err(|_| "Value must be 'true' or 'false'"))
        .optional();

    let embedded_language_formatting = long("embedded-language-formatting")
        .argument::<String>("VALUE")
        .help("Enable formatting for embedded languages. Values: auto, off")
        .parse(|s| {
            if s == "auto" || s == "off" {
                Ok(s)
            } else {
                Err("Expected auto or off")
            }
        })
        .optional();

    let experimental_sort_imports = long("experimental-sort-imports")
        .argument("JSON")
        .help("Sort import statements. Provide JSON configuration string")
        .parse(|value: String| {
            serde_json::from_str::<serde_json::Value>(&value).map_err(|err| err.to_string())
        })
        .optional();

    let format_parser = construct!(crate::FormatArgs {
        lsp,
        lang,
        config,
        thread,
        excludes,
        ignore_path,
        with_node_modules,
        indent_style,
        indent_width,
        line_ending,
        line_width,
        quote_style,
        jsx_quote_style,
        trailing_commas,
        semicolons,
        arrow_parentheses,
        bracket_spacing,
        bracket_same_line,
        attribute_position,
        expand,
        experimental_operator_position,
        experimental_ternaries,
        embedded_language_formatting,
        experimental_sort_imports,
        file,
    });
    construct!(crate::Options::Format(format_parser))
}
