# format for oxk

This code is forked from oxc.

The formatter core and option mapping track
[`ohos-rs/oxc` at `37a22a9`](https://github.com/ohos-rs/oxc/commit/37a22a93cd6ebe8474829765093cb908f0b9d299)
(oxfmt 0.85.0). CSS/SCSS/Less, GraphQL, HTML, YAML, Markdown, JSON, and TOML
use native formatters, including supported embedded languages. OXK keeps its
npm opt-in settings for Astro and Svelte and formats enabled files natively.
The npm wrapper retains its Prettier document bridge and Tailwind integration.

By default, string values use double quotes and `quoteProps` is `preserve`,
retaining explicit property quotes. Explicit `quoteProps` and `singleQuote`
options take precedence.

Static ETS / ArkTS 1.2 uses the explicit `ets-static` language mode. Call
`FormatFileStrategy::from_path_with_language` with
`ExplicitLanguage::EtsStatic`; ordinary `.ets` classification remains ArkTS
1.1.
