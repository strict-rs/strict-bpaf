## Add the parser dependency

Extend `[dependencies]` in the independent `stask/Cargo.toml`. Keep `publish = false` on the runner. Use the local `bpaf` path for the parser. Keep the runner’s patches for incoming `bpaf` requests so `template-stask` uses the same parser types. Match the runner’s source for `template-core`. Use `thiserror` for typed registration errors.

```toml
[dependencies]
bpaf = { path = "..", default-features = false }
template-core = { version = "0.17.2", registry = "cargo-strict" }
template-stask = { version = "0.17.2", registry = "cargo-strict" }
thiserror = { version = "2.1.2", registry = "cargo-strict" }
```

Let the strict runtime select its compatible derive on the same index. Patch incoming requests for the runtime at their original sources. Refresh the runner lock and inspect the selected package IDs.
