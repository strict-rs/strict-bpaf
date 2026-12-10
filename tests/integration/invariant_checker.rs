//! Positional items and commands go after everything else.

use bpaf::OptionParser;
use bpaf::Parser as _;
use bpaf::construct;
use bpaf::positional;
use bpaf::pure;
use strict_test_support::ComparisonFailure;
use strict_test_support::ensure_eq;

use super::adjacent_pair;
use super::with_switch;

/// Result of comparing the named item that is out of place
type Misplaced = Result<(), ComparisonFailure<Option<String>, Option<String>>>;

/// Require the check to complain about this item or not to complain at all
fn misplaced<T>(parser: &OptionParser<T>, expected: Option<&str>) -> Misplaced {
  let violation = parser.check_invariants().err();
  let found = violation.map(|broken| broken.misplaced.monochrome(true));
  ensure_eq(found, expected.map(str::to_owned), "named items go before positional ones").map(drop)
}

#[test]
fn positional_before_argument() -> Misplaced {
  misplaced(&with_switch(positional::<String>("a"), 'b'), Some("-b"))
}

#[test]
fn command_before_argument() -> Misplaced {
  let command = pure(()).to_options().command("xx");
  misplaced(&with_switch(command, 'b'), Some("-b"))
}

#[test]
fn positional_before_argument_nested() -> Misplaced {
  let inner = with_switch(positional::<String>("a"), 'b');
  misplaced(&inner.command("cmd").to_options(), Some("-b"))
}

#[test]
fn command_before_argument_nested() -> Misplaced {
  let inner = with_switch(pure(()).to_options().command("xx"), 'b');
  misplaced(&inner.command("cmd").to_options(), Some("-b"))
}

#[test]
fn floating_adjacent_is_ok() -> Misplaced {
  misplaced(&with_switch(adjacent_pair(), 'c'), None)
}

#[test]
fn fixed_adjacent_is_not_ok() -> Misplaced {
  let item_a = positional::<String>("A");
  let item_b = positional::<String>("B");
  let group = construct!(item_a, item_b).adjacent();
  misplaced(&with_switch(group, 'c'), Some("-c"))
}
