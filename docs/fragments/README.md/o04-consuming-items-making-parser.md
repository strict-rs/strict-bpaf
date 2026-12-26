### Choose what to parse

You can mix combinators and derives in one parser. For a named option, start a [`Cx<Named>` builder](src/docs2/short_long_env.md) with `short`, `long`, or `env`. Add aliases and `help`, then choose how to consume the option. An explicit argument takes precedence over its environment variable. Help displays the first variable name without revealing its value or whether it is set.

| Input | Parser | Result |
| --- | --- | --- |
| Optional switch | [`switch`](src/docs2/switch.md) or [`flag`](src/docs2/flag.md) | A Boolean or one of two values you supply |
| Required flag | [`req_flag`](src/docs2/req_flag.md) | Your value when the flag is present |
| Named value | [`argument`](src/docs2/argument.md) | A typed value. Use [`adjacent`](src/docs2/adjacent_argument.md) to require a single word such as `--size=4`. |
| Positional value | [`positional`](src/docs2/positional.md) | A typed value. Use [`strict`](src/docs2/positional_strict.md) to require it after `--`. |
| Subcommand | [`OptionParser::command`](src/docs2/command.md) | The result of the selected command's parser |
| Other syntax | [`any`](src/docs2/any_simple.md) or [`literal`](src/docs2/any_literal.md) | A matching value or `()` for a fixed token |
| No input | [`pure`](src/docs2/pure.md) or [`pure_with`](src/docs2/pure_with.md) | A constant or a computed value |
