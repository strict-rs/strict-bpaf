## Add the parser dependency

Extend `[dependencies]` in the independent `stask/Cargo.toml`. Keep `publish = false` on the runner. Use the local `bpaf` path for the parser. Keep the runner’s patches for incoming `bpaf` requests so `template-stask` uses the same parser types. Match the runner’s source for `template-core`. Use `thiserror` for typed registration errors.

```toml
[dependencies]
bpaf = { path = "..", default-features = false }
template-core = { version = "0.17.1", registry = "cargo-strict" }
template-stask = { version = "0.17.1", registry = "cargo-strict" }
thiserror = { version = "2.1.2", registry = "cargo-upgrade" }
```

Keep the upgrade runtime with its exact upgrade derive during bootstrap. Once the strict runtime and a compatible derive are available, select `cargo-strict` for the runtime, redirect incoming requests, remove any same-index redirects, and refresh the runner lock.
