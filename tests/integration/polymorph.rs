//! Parsers with generic types.

use std::fmt::Debug;
use std::fmt::Display;
use std::str::FromStr;

use bpaf::Parser;
use bpaf::construct;
use bpaf::long;

use super::parses;

#[test]
fn generic_argument_field() -> Result<(), impl Debug> {
  #[derive(Debug, Clone, Eq, PartialEq)]
  struct Poly<T> {
    field: T,
  }

  fn poly<T>(name: &'static str) -> impl Parser<Poly<T>>
  where
    T: FromStr + 'static,
    <T as FromStr>::Err: Display,
  {
    let field = long(name).argument("ARG");
    construct!(Poly {
      field
    })
  }

  let item_a = poly::<usize>("usize").optional();
  let item_b = poly::<u32>("u32").optional();
  let parser = construct!(item_a, item_b).to_options();

  parses(
    &parser,
    &["--usize", "12"],
    (
      Some(Poly {
        field: 12
      }),
      None,
    ),
  )?;

  parses(
    &parser,
    &["--u32", "12"],
    (
      None,
      Some(Poly {
        field: 12
      }),
    ),
  )?;

  parses(
    &parser,
    &["--u32", "12", "--usize", "24"],
    (
      Some(Poly {
        field: 24
      }),
      Some(Poly {
        field: 12
      }),
    ),
  )
}
