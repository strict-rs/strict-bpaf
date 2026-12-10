# AGENTS.md

`bpaf_cauwugo` builds the `cauwugo` binary — an alternative `cargo` frontend that dogfoods bpaf's dynamic shell completion (completing cargo subcommands, their options and option *values*, test names, and workspace binaries). It is a demonstration / eat-our-own-dogfood crate, not part of the library's published surface or core test matrix.

## Layout

- `src/main.rs` is the `cauwugo` binary entry (`[[bin]] name = "cauwugo"`); `src/lib.rs` is the library behind it.
- One module per wrapped cargo subcommand: `compile.rs` (`build` and `check`), `test.rs`, `run.rs`, `add.rs`, `clean.rs`. `opts.rs` holds the top level and target parsers, `shared.rs` the options several commands take. Each command turns itself into cargo arguments through `CargoArgs`.
- `suggest.rs` runs child processes for completion. Shells show only suggestions, so a failure becomes an `<ERROR>` one.
- `metadata.rs` uses `cargo_metadata` to enumerate the workspace (targets, test names, binaries) so parsers can offer those as **dynamic** completions — this is the part that exercises bpaf's completion under realistic, data-driven conditions.
- Built with `bpaf`'s `derive` + `autocomplete` features; switched on for the workspace via `[workspace.metadata.cauwugo] bpaf = true` in the root `Cargo.toml`.
