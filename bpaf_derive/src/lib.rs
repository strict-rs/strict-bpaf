//! # Derive macro for bpaf command line parser
//!
//! Enable `derive` on `bpaf` from `cargo-strict` to select its matching macro.

/// The `parse → lower → codegen` pipeline behind the derive.
mod derive;

use proc_macro::TokenStream;
use syn::Error;

/// Expand an annotated declaration into the function that builds its parser.
trait ParserExpansion {
  /// Return the generated function, or the diagnostic that rejects the declaration.
  fn expand_parser(self) -> syn::Result<proc_macro2::TokenStream>;
}

/// Derive macro for bpaf command line parser
///
/// See the [derive example](https://github.com/strict-rs/strict-bpaf/blob/strict/src/docs2/derive_basic_intro.md).
#[allow(
  clippy::single_call_fn,
  reason = "rustc registers this procedural-macro entry point rather than calling it through Rust source"
)]
#[proc_macro_derive(Bpaf, attributes(bpaf))]
pub fn derive_macro(input: TokenStream) -> TokenStream {
  proc_macro2::TokenStream::from(input)
    .expand_parser()
    .unwrap_or_else(Error::into_compile_error)
    .into()
}
