//! Groups of items that go next to each other.

use std::fmt::Debug;

use bpaf::OptionParser;
use bpaf::Parser;
use bpaf::construct;
use bpaf::long;
use bpaf::positional;
use bpaf::pure;
use bpaf::short;

use super::Checked;
use super::adjacent_pair;
use super::after_switch;
use super::parses;
use super::stderr;
use super::stdout;
use super::with_switch;

/// Pair of `-a X` and the switch `-c`
type PairAndSwitch = (((), usize), bool);

/// Pair of an optional `-a X` and the switch `-c`
type OptionalPairAndSwitch = (Option<((), usize)>, bool);

/// Parser for `-a X`, restricted with `start_adjacent`
fn start_adjacent_pair() -> impl Parser<((), usize)> {
  let flag = short('a').req_flag(());
  let number = positional::<usize>("X");
  construct!(flag, number).start_adjacent()
}

/// Parser for `-a B C`, restricted with `adjacent`
fn flag_and_positionals() -> impl Parser<((), usize, usize)> {
  let flag = short('a').req_flag(());
  let item_b = positional::<usize>("B");
  let item_c = positional::<usize>("C");
  construct!(flag, item_b, item_c).adjacent()
}

/// Parser for `-a -b=B -c=C`, restricted with `adjacent`
fn flag_and_arguments() -> impl Parser<((), usize, usize)> {
  let flag = short('a').req_flag(());
  let item_b = short('b').argument::<usize>("B");
  let item_c = short('c').argument::<usize>("C");
  construct!(flag, item_b, item_c).adjacent()
}

/// Require `parser` to accept `-a X` at the front and to fail without it
fn requires_pair(parser: &OptionParser<PairAndSwitch>) -> Checked<PairAndSwitch> {
  parses(parser, &["-a", "1"], (((), 1), false))?;
  parses(parser, &["-a", "1", "-c"], (((), 1), true))?;
  stderr(parser, &["-c"], "expected `-a`, pass `--help` for usage information")?;
  stderr(parser, &[], "expected `-a`, pass `--help` for usage information")
}

/// Require `parser` to accept `-a X` at the front and to succeed without it
fn finds_optional_pair(parser: &OptionParser<OptionalPairAndSwitch>) -> Checked<OptionalPairAndSwitch> {
  parses(parser, &["-a", "1"], (Some(((), 1)), false))?;
  parses(parser, &["-a", "1", "-c"], (Some(((), 1)), true))?;
  parses(parser, &["-c"], (None, true))
}

#[test]
fn test_adjacent() -> Result<(), impl Debug> {
  let item_a = short('a').req_flag(());
  let item_b = short('b').switch();
  let item_c = short('c').switch();
  let parser = construct!(item_a, item_b, item_c).adjacent().many().to_options();

  // adjacent groups here argument
  // -a [-b] -c  | -a -b [-c] | -a -b -c
  parses(&parser, &["-a", "-c", "-a", "-b", "-a", "-b", "-c"], vec![
    ((), false, true),
    ((), true, false),
    ((), true, true),
  ])?;

  parses(&parser, &["-a"], vec![((), false, false)])?;

  parses(&parser, &["-a", "-c"], vec![((), false, true)])?;

  parses(&parser, &[], Vec::new())
}

#[test]
fn start_adjacent_basic() -> Result<(), impl Debug> {
  // `start_adjacent` is the left-anchored variant of `adjacent`: the consumed block must begin
  // at the current position with nothing unparsed to its left.
  let item_a = short('a').req_flag(());
  let item_b = short('b').switch();
  let item_c = short('c').switch();
  let parser = construct!(item_a, item_b, item_c).start_adjacent().to_options();

  parses(&parser, &["-a", "-b", "-c"], ((), true, true))?;

  parses(&parser, &["-a"], ((), false, false))
}

#[test]
fn start_adjacent_left_anchors() -> Result<(), impl Debug> {
  let parser = with_switch(start_adjacent_pair().optional(), 'c');

  // A pair at the front and no pair at all are parsed the same way as in `test_adjacent_prefix`.
  finds_optional_pair(&parser)?;

  // `start_adjacent` does not look past the unparsed `-c`, so nothing consumes `-a 1`.
  stderr(&parser, &["-c", "-a", "1"], "`-a` is not expected in this context")
}

#[test]
fn adjacent_finds_block_regardless_of_position() -> Result<(), impl Debug> {
  let parser = with_switch(adjacent_pair(), 'c');
  requires_pair(&parser)?;

  // `adjacent` looks past the unparsed `-c`.
  parses(&parser, &["-c", "-a", "1"], (((), 1), true))
}

#[test]
fn start_adjacent_requires_the_block_at_the_front() -> Result<(), impl Debug> {
  let parser = with_switch(start_adjacent_pair(), 'c');
  requires_pair(&parser)?;

  // `start_adjacent` does not look past the unparsed `-c`.
  stderr(
    &parser,
    &["-c", "-a", "1"],
    "expected `-a`, got `-a`. Pass `--help` for usage information",
  )
}

#[test]
fn start_adjacent_allows_parsed_items_to_its_left() -> Result<(), impl Debug> {
  // `-c` is parsed first, so `-a 1` is at the front of the unparsed items.
  let start_adjacent = after_switch('c', start_adjacent_pair());
  let adjacent = after_switch('c', adjacent_pair());

  parses(&start_adjacent, &["-c", "-a", "1"], (true, ((), 1)))?;
  parses(&adjacent, &["-c", "-a", "1"], (true, ((), 1)))
}

#[test]
fn adjacent_block_requires_contiguous_items() -> Result<(), impl Debug> {
  let adjacent = with_switch(adjacent_pair().optional(), 'c');
  let start_adjacent = with_switch(start_adjacent_pair().optional(), 'c');

  // `-a` starts the pair, so `optional` does not hide the missing number.
  let error = "expected `X`, pass `--help` for usage information";
  stderr(&adjacent, &["-a", "-c", "1"], error)?;
  stderr(&start_adjacent, &["-a", "-c", "1"], error)
}

#[test]
fn adjacent_many_collects_repeated_blocks() -> Result<(), impl Debug> {
  let adjacent = adjacent_pair().many().to_options();
  let start_adjacent = start_adjacent_pair().many().to_options();

  parses(&adjacent, &["-a", "1", "-a", "2"], vec![((), 1), ((), 2)])?;
  parses(&start_adjacent, &["-a", "1", "-a", "2"], vec![((), 1), ((), 2)])?;

  // Nothing consumes `-c`.
  let error = "`-c` is not expected in this context";
  stderr(&adjacent, &["-c", "-a", "1", "-a", "2"], error)?;
  stderr(&start_adjacent, &["-c", "-a", "1", "-a", "2"], error)
}

#[test]
fn test_adjacent_prefix() -> Result<(), impl Debug> {
  let parser = with_switch(adjacent_pair().optional(), 'c');
  finds_optional_pair(&parser)?;

  parses(&parser, &["-c", "-a", "1"], (Some(((), 1)), true))
}

#[test]
fn adjacent_error_message_pos_single() -> Result<(), impl Debug> {
  let parser = with_switch(flag_and_positionals(), 'd');

  stderr(&parser, &["-a", "10"], "expected `C`, pass `--help` for usage information")
}

#[test]
fn adjacent_error_message_arg_single() -> Result<(), impl Debug> {
  let parser = with_switch(flag_and_arguments(), 'd');

  stderr(
    &parser,
    &["-a", "10"],
    "expected `-b=B`, got `10`. Pass `--help` for usage information",
  )
}

#[test]
fn adjacent_error_message_pos_many() -> Result<(), impl Debug> {
  let parser = with_switch(flag_and_positionals().many(), 'd');

  stderr(&parser, &["-a", "10"], "expected `C`, pass `--help` for usage information")
}

#[test]
fn adjacent_error_message_arg_many() -> Result<(), impl Debug> {
  let parser = with_switch(flag_and_arguments().many(), 'd');

  // this should ask for -b or -c and complain on 10...
  stderr(
    &parser,
    &["-a", "10"],
    "expected `-b=B`, got `10`. Pass `--help` for usage information",
  )
}

#[test]
fn adjacent_is_adjacent() -> Result<(), impl Debug> {
  let parser = adjacent_pair().map(|pair| pair.1).many().to_options();

  stderr(
    &parser,
    &["-a", "-a", "10", "20"],
    "expected `X`, pass `--help` for usage information",
  )?;

  parses(&parser, &["-a", "10", "-a", "20"], vec![10, 20])
}

#[test]
fn adjacent_with_switch() -> Result<(), impl Debug> {
  let parser = with_switch(adjacent_pair().map(|pair| pair.1).many(), 'c');

  parses(&parser, &["-a", "10", "-c"], (vec![10], true))?;

  parses(&parser, &["-a", "10", "-c", "-a", "20"], (vec![10, 20], true))?;

  parses(&parser, &["-c", "-a", "10", "-a", "20"], (vec![10, 20], true))
}

#[test]
fn adjacent_limits_commands() -> Result<(), impl Debug> {
  let parser = after_switch('s', pure(()).to_options().command("a").adjacent());

  parses(&parser, &["a", "-s"], (true, ()))
}

#[test]
fn commands_and_adjacent() -> Result<(), impl Debug> {
  let eat = positional::<String>("FOOD")
    .to_options()
    .command("eat")
    .help("eat something")
    .adjacent();

  let sleep = long("time")
    .argument::<String>("HOURS")
    .to_options()
    .command("sleep")
    .help("sleep for a bit")
    .adjacent();

  let parser = after_switch('s', construct!([eat, sleep]));

  parses(&parser, &["sleep", "--time", "12", "-s"], (true, "12".to_owned()))?;

  stdout(
    &parser,
    &["--help"],
    "\
Usage: [-s] COMMAND ...

Available options:
    -s
    -h, --help  Prints help information

Available commands:
    eat         eat something
    sleep       sleep for a bit
",
  )
}

#[test]
fn two_adjacent_args() -> Result<(), impl Debug> {
  let x = short('x').argument::<usize>("X");
  let y = short('y').argument::<usize>("Y");
  let parser = with_switch(construct!(x, y).adjacent(), 'c');

  parses(&parser, &["-x", "3", "-y", "4", "-c"], ((3, 4), true))?;

  // they are adjacent to each other, but the way it is coded currently - they must be adjacent
  // to the first element.
  // Proper fix is to split "adjacent" into "adjacent to" and "adjacent block"

  // let r = parser.run_inner(&["-y", "3", "-x", "4", "-c"]).unwrap();
  // assert_eq!(r, ((4, 3), true));

  stderr(
    &parser,
    &["-y", "3", "-c", "-x", "4"],
    "expected `-y=Y`, pass `--help` for usage information",
  )
}
