# bpaf ![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue) [![Source Code Repository](https://img.shields.io/badge/Code-On%20GitHub-blue?logo=GitHub)](https://github.com/strict-rs/strict-bpaf) [![Rust Version: 1.100.0](https://img.shields.io/badge/rustc-1.100.0-orange.svg)](https://github.com/rust-lang/rust/releases/tag/1.100.0)

Build a command-line parser with combinators or `#[derive(Bpaf)]`. Both use the same synchronous parser. Use `run_with` to return an exit code from `main` or `run` to handle a typed `RunFailure` yourself.
