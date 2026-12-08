### Improving user experience

`bpaf` would use doc comments on fields and structures in derive mode and and values passed in
various `help` methods to generate `--help` documentation, you can further improve it using
those methods:

* [`hide_usage`][__link48] and [`hide`][__link49] - hide the parser from
  generated *Usage* line or whole generated help
* [`group_help`][__link50] and [`with_group_help`][__link51] -
  add a common description shared by several parsers
* [`custom_usage`][__link52] - customize usage for a primitive or composite parser
* [`usage`][__link53] and [`with_usage`][__link54] lets you to
  customize whole usage line as a whole either by completely overriding it or by building around it.

By default with completion enabled `bpaf` would complete names for flags, arguments and
commands. You can also generate completion for argument values, possible positionals, etc.
This requires enabling **autocomplete** cargo feature.

* [`complete`][__link55] and [`complete_shell`][__link56]

And finally you can generate documentation for command line in markdown, html and manpage
formats using [`render_markdown`][__link57], [`render_html`][__link58] and [`render_manpage`][__link59], for more detailed info see
[`doc`][__link60] module
