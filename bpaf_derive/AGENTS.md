# AGENTS.md

`bpaf_derive` is the `#[derive(Bpaf)]` proc-macro crate (proc-macros must be their own crate). It has no runtime: it turns annotated `struct`/`enum` definitions into the same combinatoric parser code a user would write by hand against `bpaf`. It is enabled through `bpaf`'s `derive` feature — depend on `bpaf` with that feature, not on this crate directly.

## Pipeline — `derive.rs` runs `parse → lower → codegen`

Everything lives under the `derive` module; `lib.rs` holds only the macro entry point and the trait it calls. Items shared between stages are `pub(super)`.

- **Stage A · `parse.rs`** — a hybrid front end. `darling` (`ast::Data`/`FromField`/`FromVariant`) reads the outer shape: struct or enum, the field/variant list and the forwarded attributes. The ordered, position-sensitive `#[bpaf(...)]` grammar is deliberately NOT handed to darling: it is parsed by hand-written `syn::Parse` types in `attrs.rs` (`FieldAttrs`, `Name`, `Consumer`, `Post`) and `td.rs` (`TopInfo`, `Mode`, `VariantAttrs`), which share the `each_keyword` loop. A call that needs no resolution is parsed straight into its `ir` type, next to the span that errors point at.
- **Stage B · `lower.rs` → `ir.rs`** — all resolution and validation: consumer inference, implicit `optional`/`many`, names, command-name defaulting, help splitting. The `ir` tree is pure data (**no spans, no `Result`**), so codegen cannot fail: anything invalid becomes a `compile_error!` here or in stage A. `golden_ir` in `lower.rs` pins the resolved shapes.
- **Stage C · `codegen.rs`** — `impl ToTokens for ir::*`, emitting `::bpaf::…` free-fn/method chains and `construct!{…}`. With `#[bpaf(path(...))]`, `custom_path.rs` reparses the result and replaces `::bpaf`, including in expressions copied from annotations.

## Invariants & tests

- **Emitted tokens are a contract.** `top_tests.rs` and `field_tests.rs` compare them as text; change an expectation only when the generated code is meant to change.
- **`use ::bpaf::Parser;` is emitted only when the generated chain calls a method of that trait**, because an unused import would be a warning in the user's crate. Methods of `Cx` such as `switch`, `adjacent`, `catch` or `strict` don't need it, and `construct!` has its own import. When a method moves between `Cx` and `Parser`, update `is_parser_method` in `ir.rs`.
- Compile-fail messages are asserted from the **main crate** via trybuild (`../tests/ui/*.rs`), to avoid a `bpaf_derive → bpaf` dev-dependency cycle.
- Keep `bpaf_derive` and `darling` on the same `syn 3.x` package. Unrelated transitive `syn 2.x` packages elsewhere in the workspace graph do not violate this.
