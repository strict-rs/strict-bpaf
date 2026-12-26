### Cargo features

The following features are opt-in.

| Feature | What it enables |
| --- | --- |
| `derive` | The matching `bpaf_derive` dependency and the `bpaf::Bpaf` reexport |
| `batteries` | [Helpers](src/engine/batteries.rs) built with the public parser API, including verbosity and toggle flags |
| `autocomplete` | Shell completion for names and values |
| `bright-color`, `dull-color` | Terminal styling for help and diagnostics. When both are enabled, `dull-color` takes precedence. |
| `docgen` | [Documentation generation](src/engine/doc.rs) from your application's help |
| `extradocs` | The parser tutorials, guides, and examples in local Rustdoc |

Color support adds optional dependencies. To let application users select a palette at build time, forward the features in your `Cargo.toml`.

```toml
[features]
bright-color = ["bpaf/bright-color"]
dull-color = ["bpaf/dull-color"]
```
