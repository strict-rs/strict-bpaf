//! Internal owner of the derive pipeline: parse the declaration, resolve it, generate the parser.

/// Field annotations and the keyword grammar shared by every annotation.
mod attrs;
/// Token generation for the resolved tree.
mod codegen;
/// Rewriting of `::bpaf` for crates that reach it through another path.
mod custom_path;
/// Field type shapes that select implicit behavior.
mod field;
/// Help text attached to generated parsers.
mod help;
/// Resolved tree handed to code generation.
mod ir;
/// Validation, name inference and defaulting.
mod lower;
/// Declaration structure and its annotations as written.
mod parse;
/// Top-level and enum-variant annotations.
mod td;
/// Argument parsing, case conversion and doc-comment text.
mod utils;

#[cfg(test)]
mod field_tests;
#[cfg(test)]
mod top_tests;

use proc_macro2::TokenStream;
use quote::ToTokens as _;
use syn::Result;

impl crate::ParserExpansion for TokenStream {
  fn expand_parser(self) -> Result<TokenStream> {
    let top = lower::lower(parse::parse(self)?)?;
    let generated = top.to_token_stream();
    let Some(bpaf_path) = top.bpaf_path else {
      return Ok(generated);
    };
    custom_path::rewrite(generated, bpaf_path)
  }
}

/// Rendered output shared by the token suites.
#[cfg(test)]
mod expansion {
  use proc_macro2::TokenStream;
  use strict_test_support::ComparisonFailure;
  use strict_test_support::ensure_eq;
  use syn::Error;

  /// Generated source, or the diagnostic that replaced it. Neither tokens nor `syn` errors compare.
  type Rendered = Result<String, String>;

  /// Outcome of comparing one expansion with its expectation.
  pub(super) type ExpansionCheck = Result<(), ComparisonFailure<Rendered, Rendered>>;

  /// Require an expansion to generate exactly the `expected` tokens.
  pub(super) fn ensure_generates(expansion: Result<TokenStream, Error>, expected: &TokenStream) -> ExpansionCheck {
    ensure_rendered(expansion, Ok(expected.to_string()))
  }

  /// Require an expansion to be rejected with exactly the `expected` diagnostic.
  pub(super) fn ensure_rejected(expansion: Result<TokenStream, Error>, expected: &str) -> ExpansionCheck {
    ensure_rendered(expansion, Err(expected.to_owned()))
  }

  /// Compare the rendered form of an expansion.
  fn ensure_rendered(expansion: Result<TokenStream, Error>, expected: Rendered) -> ExpansionCheck {
    let rendered = expansion
      .map(|tokens| tokens.to_string())
      .map_err(|diagnostic| diagnostic.to_string());
    ensure_eq(rendered, expected, "the derive produces the expected tokens or diagnostic").map(drop)
  }
}
