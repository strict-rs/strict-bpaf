# AGENTS.md

`legacy` is a minimal smoke-test crate: a tiny `bpaf` parser built with the `derive`, `autocomplete`, and `docgen` features. Its only job is to compile and run the public API on the workspace's declared `rust-version`, so an accidental rise in what `bpaf`/`bpaf_derive` require surfaces here instead of in a downstream user's build. It is not published and adds no library surface.

- Check the floor with `cargo +1.100 run -p legacy -- --help`; a failure means the core started needing a newer rustc than `rust-version` declares.
- Keep it tiny — exercise the public API in a way that surfaces MSRV/edition regressions, nothing more.
