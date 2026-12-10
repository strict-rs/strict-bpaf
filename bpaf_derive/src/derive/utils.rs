use std::mem;

use syn::Attribute;
use syn::Expr;
use syn::ExprLit;
use syn::Lit;
use syn::Meta;
use syn::MetaNameValue;
use syn::Result;
use syn::parenthesized;
use syn::parse::Parse;
use syn::parse::ParseStream;
use syn::token;

/// Parse a required argument: `(T)`.
pub(super) fn parse_arg<T: Parse>(input: ParseStream<'_>) -> Result<T> {
  let content;
  let _paren: token::Paren = parenthesized!(content in input);
  content.parse()
}

/// Parse an optional argument: `(T)` or nothing at all.
pub(super) fn parse_opt_arg<T: Parse>(input: ParseStream<'_>) -> Result<Option<T>> {
  input.peek(token::Paren).then(|| parse_arg(input)).transpose()
}

/// Parse two required arguments: `(A, B)`.
pub(super) fn parse_arg2<A: Parse, B: Parse>(input: ParseStream<'_>) -> Result<(A, B)> {
  let content;
  let _paren: token::Paren = parenthesized!(content in input);
  let first = content.parse()?;
  let _comma: token::Comma = content.parse()?;
  Ok((first, content.parse()?))
}

/// Text of a doc comment line, without the space that follows the slashes.
#[allow(
  clippy::single_call_fn,
  reason = "decoding the attribute form of a doc comment is unrelated to telling attributes apart, which its caller does"
)]
pub(super) fn doc_comment(attr: &Attribute) -> Option<String> {
  let Meta::NameValue(MetaNameValue {
    value: Expr::Lit(ExprLit {
      lit: Lit::Str(ref literal),
      ..
    }),
    ..
  }) = attr.meta
  else {
    return None;
  };
  let line = literal.value();
  Some(line.strip_prefix(' ').map(str::to_owned).unwrap_or(line))
}

/// `FooBar` to `foo_bar`.
pub(super) fn to_snake_case(input: &str) -> String {
  to_custom_case(input, '_')
}

/// `FooBar` to `foo-bar`.
pub(super) fn to_kebab_case(input: &str) -> String {
  to_custom_case(input, '-')
}

/// Lowercase an identifier and put `separator` between its words.
fn to_custom_case(input: &str, separator: char) -> String {
  let mut converted = String::with_capacity(input.len());
  for letter in input.strip_prefix("r#").unwrap_or(input).chars() {
    if letter == '-' || letter == '_' {
      converted.push(separator);
      continue;
    }
    if letter.is_ascii_uppercase() && !converted.is_empty() {
      converted.push(separator);
    }
    converted.push(letter.to_ascii_lowercase());
  }
  converted
}

/// A doc comment split into the sections of a help message by double blank lines.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct DocSections {
  /// First block.
  pub(super) descr:  Option<String>,
  /// Second block, unless it is empty.
  pub(super) header: Option<String>,
  /// All the remaining blocks, unless they are empty.
  pub(super) footer: Option<String>,
}

impl DocSections {
  /// Split the text of a doc comment.
  pub(super) fn split(text: &str) -> Self {
    let mut blocks = doc_blocks(text).into_iter();
    let descr = blocks.next();
    let header = blocks.next().filter(|block| !block.is_empty());
    let rest = blocks.skip_while(String::is_empty).collect::<Vec<_>>().join("\n");
    Self {
      descr,
      header,
      footer: (!rest.is_empty()).then_some(rest),
    }
  }
}

/// Split text into blocks separated by two blank lines. A single blank line stays in its block.
#[allow(
  clippy::single_call_fn,
  reason = "block splitting is specified and tested on its own, before blocks are assigned to help sections"
)]
fn doc_blocks(text: &str) -> Vec<String> {
  let mut blocks = Vec::new();
  let mut current = String::new();
  let mut after_blank = false;
  for line in text.lines() {
    if !line.is_empty() {
      if after_blank {
        current.push('\n');
      }
      current.push_str(line);
      current.push('\n');
      after_blank = false;
    } else if after_blank {
      blocks.push(mem::take(&mut current).trim_end().to_owned());
      after_blank = false;
    } else {
      after_blank = true;
    }
  }
  if !current.is_empty() {
    blocks.push(current.trim_end().to_owned());
  }
  blocks
}

#[cfg(test)]
mod tests {
  use strict_test_support::ComparisonFailure;
  use strict_test_support::ensure_eq;

  use super::DocSections;
  use super::doc_blocks;
  use super::to_snake_case;

  /// Outcome of splitting text into blocks.
  type BlockCheck = Result<(), ComparisonFailure<Vec<String>, Vec<&'static str>>>;

  /// Require `text` to split into exactly the `expected` blocks.
  fn ensure_blocks(text: &str, expected: Vec<&'static str>) -> BlockCheck {
    ensure_eq(doc_blocks(text), expected, "double blank lines separate blocks").map(drop)
  }

  #[test]
  fn check_to_snake_case() -> BlockCheck {
    ensure_eq(
      ["Foo", "FooBar", "FOO", "r#in"].map(to_snake_case).to_vec(),
      vec!["foo", "foo_bar", "f_o_o", "in"],
      "words are separated and the raw prefix is dropped",
    )
    .map(drop)
  }

  #[test]
  fn splitter_preserves_line_breaks() -> BlockCheck {
    ensure_blocks("a\nb", vec!["a\nb"])?;
    ensure_blocks("a\n\nb", vec!["a\n\nb"])?;
    ensure_blocks("a\n\n\nb", vec!["a", "b"])
  }

  #[test]
  fn splitter_with_code_blocks() -> BlockCheck {
    ensure_blocks("Make a tree\n\n\n\n\nExamples:\n\n```sh\ncargo 1\ncargo 2\n```", vec![
      "Make a tree",
      "",
      "Examples:\n\n```sh\ncargo 1\ncargo 2\n```",
    ])
  }

  #[test]
  fn sections_skip_an_empty_header_and_join_the_rest() -> Result<(), Box<ComparisonFailure<DocSections, DocSections>>> {
    ensure_eq(
      DocSections::split("descr\n\n\n\n\nfooter\n\n\nmore"),
      DocSections {
        descr:  Some("descr".to_owned()),
        header: None,
        footer: Some("footer\nmore".to_owned()),
      },
      "an empty second block leaves the header unset",
    )
    .map(drop)
    .map_err(Box::new)
  }
}
