# AGENTS.md

`docs2` generates the per-feature example pages `../src/docs2/*.md` that the library's doc comments embed via `#[doc = include_str!("docs2/<name>.md")]`. It is an unpublished build crate. It runs real parsers and captures their `--help` / output, so the rendered docs cannot drift from actual behavior.

## How it works

- Each `tests/pages/<name>/` directory is one example page holding a **required** `cases.md` and some of: `combine.rs` (a combinatoric `options()`) and `derive.rs` (a derive `options()`). A page with neither shows and runs the workspace example `../examples/<name>.rs`. Items that both parsers use go in `shared.rs`, and the page shows them after each parser, so each one is still a complete program.
- `tests/pages/<name>.rs` is the page's module. It declares the parser modules and calls `page!(both)`, `page!(both, "shared.rs")`, `page!(combine)`, `page!(derive)`, or `page!(example)` from `tests/pages/main.rs`, which adds the tests. `main.rs` declares every page module, so a new page needs its directory, its module file and a `mod` line there. A page that shows the `combine.rs` of another page is a module inside that page's module file with `page!(combine of super, "<script>.md", Shown)`. Its script is in the same directory, and `Hidden` in place of `Shown` leaves the imports out.
- Every page gets an `all_the_test_cases` test. It starts a child process that runs the ignored `render` test next to it with `USER=pacak`, so pages never contain the environment of whoever runs them. Pages with parsers also get `parsers_keep_the_invariants`, which runs bpaf's `check_invariants` on each parser.
- `cases.md` is a line-oriented script read when the test runs: `> <args>` runs the parser on those args and renders result/help/error; a bare `>` runs it with no args; `zsh> <args>` renders a live shell completion; every other line is copied through as explanatory prose — **this is where intra-doc links live**. Pages with `zsh>` lines need the `comptester` feature, so their module files are compiled only with it.
- `render_page` in `src/lib.rs` builds the markdown. Parsers run in process and their outcome renders as a `<div class='bpaf-doc'>` block. With both styles, the combinatoric and derive parsers must give the same result. An example runs as a program: `build.rs` builds the examples that have a page in release, and the page shows what the program prints, in a `<pre>` block. The renderer writes `../src/docs2/<name>.md` only when it changed.
- Parser sources are ordinary modules under the workspace lints and formatter, and pages show them with three changes. A line with nothing but `//` hides the block of imports right after it, so put one before each import block the page should leave out. `pub(super)` becomes `pub`, and `#[allow(…)]` attributes are left out. Pages built from an example show it as is.

## Regenerate

- `cargo test -p docs2` — runs the page tests, which rewrite `../src/docs2/*.md` in place. Add `--features comptester` to also render the pages with `zsh>` blocks (needs `zsh` + a pty — see `../comptester`).
- **Edit the sources here, never `../src/docs2/*.md`** (build outputs). Because `cases.md` prose is copied verbatim, fix link targets and wording in `cases.md`, then regenerate.
