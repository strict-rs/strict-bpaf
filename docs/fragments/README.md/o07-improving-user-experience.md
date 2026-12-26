### Customize help and completion

`bpaf` builds `--help` from doc comments on derived types and fields, or from [`help`](src/docs2/help.md) on a builder.

- [`hide_usage`](src/docs2/hide_usage.md) omits a parser from the usage line. [`hide`](src/docs2/hide.md) hides it throughout the help.
- [`group_help`](src/docs2/group_help.md) and [`with_group_help`](src/docs2/with_group_help.md) give several parsers a common description.
- [`custom_usage`](src/docs2/custom_usage.md) controls one parser's usage. [`usage`](src/docs2/usage.md) replaces the entire line, and [`with_usage`](src/docs2/with_usage.md) lets you build on the generated line.

With `autocomplete`, the shell can suggest flag, argument, and command names. Use [`complete`](src/docs2/complete.md) or `complete_shell` to suggest values. With `docgen`, [`OptionParser`](src/engine/info.rs) can render the same help as Markdown, HTML, or a manual page using `render_markdown`, `render_html`, or `render_manpage`.
