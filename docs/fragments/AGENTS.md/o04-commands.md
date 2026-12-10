## Generated Product Documentation

These are build outputs. Edit their sources, then regenerate:

- `src/docs2/*.md` → `cargo test -p docs2` (see `docs2/AGENTS.md`).
- `src/_documentation.rs` → `cargo run -p documentation` (see `documentation/AGENTS.md`).
- `README.md` → `just gen-md`, from `docs/fragments/README.md/`. The `//!` docs in `src/lib.rs` cover the same ground for docs.rs, so update both when the quick start changes.

The compile-diagnostic cases for `#[derive(Bpaf)]` live in `tests/ui/`: files directly inside it must fail to compile, and files in `tests/ui/pass/` must compile and run.
