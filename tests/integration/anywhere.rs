//! Items that can go in any position.

use std::fmt::Debug;

use bpaf::OptionParser;
use bpaf::Parser as _;
use bpaf::any;
use bpaf::construct;
use bpaf::positional;
use bpaf::short;
use strict_test_support::ensure_eq;

use super::Checked;
use super::Message;
use super::adjacent_pair;
use super::parses;
use super::stderr;
use super::with_switch;

#[test]
fn parse_anywhere_positional() -> Result<(), impl Debug> {
  let item_a = any("X", |word| (word != "--help").then_some(word))
    .help("all the things")
    .anywhere();

  let item_b = short('b').help("batch mode").switch();
  let parser: OptionParser<(String, bool)> = construct!(item_a, item_b).to_options();

  let expected = "\
Usage: X [-b]

Available options:
    X           all the things
    -b          batch mode
    -h, --help  Prints help information
";

  // invariants hold because "anywhere" prevents anything inside from being positional
  let observed = (parser.run_inner(&["--help"]).map_err(Message::from), parser.check_invariants());
  ensure_eq(observed, (Err(Message::Stdout(expected.to_owned())), Ok(())), "parser is valid")
    .map(drop)
    .map_err(Box::new)
}

/// Errors a parser for `-a X` and `-c` shows for each kind of incomplete or invalid pair
struct PairErrors<'a> {
  /// `3 -a`, the number is before the flag
  number_first:   &'a str,
  /// `-a` without a number, with or without `-c` on either side
  missing_number: &'a str,
  /// `-a 221b`, with or without `-c` on either side
  invalid_number: &'a str,
}

impl PairErrors<'_> {
  /// Require `parser` to show these errors
  fn ensure_shown_by<T: PartialEq>(&self, parser: &OptionParser<T>) -> Checked<T> {
    stderr(parser, &["3", "-a"], self.number_first)?;

    stderr(parser, &["-a"], self.missing_number)?;
    stderr(parser, &["-c", "-a"], self.missing_number)?;
    stderr(parser, &["-a", "-c"], self.missing_number)?;

    stderr(parser, &["-a", "221b"], self.invalid_number)?;
    stderr(parser, &["-c", "-a", "221b"], self.invalid_number)?;
    stderr(parser, &["-a", "221b", "-c"], self.invalid_number)
  }
}

#[test]
fn parse_anywhere_no_catch() -> Result<(), impl Debug> {
  let errors = PairErrors {
    number_first:   "expected `X`, pass `--help` for usage information",
    missing_number: "expected `X`, pass `--help` for usage information",
    invalid_number: "couldn't parse `221b`: invalid digit found in string",
  };

  errors.ensure_shown_by(&with_switch(adjacent_pair(), 'c'))
}

#[test]
fn anywhere_catch_optional() -> Result<(), impl Debug> {
  let parser = with_switch(adjacent_pair().optional().catch(), 'a');

  parses(&parser, &["-a", "10"], (Some(((), 10)), false))?;

  parses(&parser, &["-a"], (None, true))?;

  parses(&parser, &[], (None, false))
}

#[test]
fn anywhere_catch_many() -> Result<(), impl Debug> {
  let parser = with_switch(adjacent_pair().many().catch(), 'a');

  parses(&parser, &["-a"], (vec![], true))?;

  parses(&parser, &["-a", "10"], (vec![((), 10)], false))?;

  parses(&parser, &[], (Vec::new(), false))
}

#[test]
fn anywhere_catch_fallback() -> Result<(), impl Debug> {
  let parser = with_switch(adjacent_pair().fallback(((), 10)), 'a');

  parses(&parser, &["-a", "12"], (((), 12), false))?;

  parses(&parser, &["-a"], (((), 10), true))?;

  parses(&parser, &[], (((), 10), false))
}

#[test]
fn parse_anywhere_catch_optional() -> Result<(), impl Debug> {
  // `optional` with `catch` succeeds without consuming anything, so `-a` is left for other parsers.
  let errors = PairErrors {
    number_first:   "`3` is not expected in this context",
    missing_number: "`-a` is not expected in this context",
    invalid_number: "`-a` is not expected in this context",
  };

  errors.ensure_shown_by(&with_switch(adjacent_pair().optional().catch(), 'c'))
}

#[test]
fn anywhere_literal() -> Result<(), impl Debug> {
  let tag = any("-mode", |word: String| (word == "-mode").then_some(()));
  let mode = positional::<usize>("value");
  let parser = with_switch(construct!(tag, mode).adjacent().many().catch(), 'b');

  parses(&parser, &["-b", "-mode", "12"], (vec![((), 12)], true))?;

  parses(&parser, &["-mode", "12", "-b"], (vec![((), 12)], true))?;

  parses(&parser, &["-mode", "12"], (vec![((), 12)], false))
}
