//! Positional items.

use std::fmt::Debug;

use bpaf::OptionParser;
use bpaf::Parser as _;
use bpaf::construct;
use bpaf::positional;
use bpaf::short;

use super::Checked;
use super::parses;
use super::stderr;
use super::stdout;
use super::with_switch;

/// Require `--help` to explain that this named item goes after a positional one
fn misplaced<T: PartialEq>(parser: &OptionParser<T>, name: &str) -> Checked<T> {
  let message = format!(
    "bpaf usage BUG: all positional and command items must be placed in the right most position of the\nstructure or tuple they are in \
     but {name} breaks this rule. See bpaf documentation for `positional` for\ndetails."
  );
  stderr(parser, &["--help"], &message)
}

#[test]
fn positional_with_help() -> Result<(), impl Debug> {
  let user = positional::<String>("USER").help("github user\nin two lines");
  let api = positional::<String>("API_KEY").help("api key to use");
  let parser = construct!(user, api).to_options();

  stdout(
    &parser,
    &["--help"],
    "\
Usage: USER API_KEY

Available positional items:
    USER        github user in two lines
    API_KEY     api key to use

Available options:
    -h, --help  Prints help information
",
  )
}

#[test]
fn help_for_positional() -> Result<(), impl Debug> {
  let item_c = positional::<String>("C").help("help for\nc");
  let item_d = positional::<String>("DDD").help("help for\nddd");
  let parser = construct!(item_c, item_d).to_options();
  stdout(
    &parser,
    &["--help"],
    "\
Usage: C DDD

Available positional items:
    C           help for c
    DDD         help for ddd

Available options:
    -h, --help  Prints help information
",
  )
}

#[test]
fn dash_is_positional() -> Result<(), impl Debug> {
  let item_a = positional::<String>("FILE");
  let parser = item_a.to_options();
  parses(&parser, &["-"], "-".to_owned())
}

#[test]
fn helpful_error_message() -> Result<(), impl Debug> {
  let parser = positional::<String>("FOO")
    .some("you need to specify at least one FOO")
    .to_options();

  stderr(&parser, &[], "you need to specify at least one FOO")
}

#[test]
fn positional_argument() -> Result<(), impl Debug> {
  let parser = positional::<String>("FILE")
    .help("file name")
    .group_help("File to process")
    .to_options();

  stdout(
    &parser,
    &["--help"],
    "\
Usage: FILE

File to process
    FILE        file name

Available options:
    -h, --help  Prints help information
",
  )
}

#[test]
fn positional_help_complain_1() -> Result<(), impl Debug> {
  let parser = with_switch(positional::<String>("a"), 'b');

  misplaced(&parser, "-b")
}

#[test]
fn positional_help_complain_2() -> Result<(), impl Debug> {
  let item_a = positional::<String>("a");
  let item_b = short('b').switch();
  let parser = with_switch(construct!(item_b, item_a), 'c');

  misplaced(&parser, "-c")
}

#[test]
fn positional_help_complain_3() -> Result<(), impl Debug> {
  let item_a = positional::<String>("a");
  let item_b = short('b').argument::<String>("B");
  let parser = with_switch(construct!([item_b, item_a]), 'c');

  misplaced(&parser, "-c")
}

#[test]
fn positional_help_complain_4() -> Result<(), impl Debug> {
  let item_a = positional::<String>("a");
  let item_b = short('b').argument::<String>("B");
  let parser = construct!([item_b, item_a]).to_options();

  stdout(
    &parser,
    &["--help"],
    "Usage: (-b=B | <a>)\n\nAvailable options:\n    -b=B\n    -h, --help  Prints help information\n",
  )
}

#[test]
fn strictly_positional() -> Result<(), impl Debug> {
  let parser = positional::<String>("A").strict().to_options();

  stdout(
    &parser,
    &["--help"],
    "Usage: -- A\n\nAvailable options:\n    -h, --help  Prints help information\n",
  )?;

  stderr(&parser, &["a"], "expected `A` to be on the right side of `--`")?;

  parses(&parser, &["--", "a"], "a".to_owned())?;

  stderr(&parser, &["a", "--"], "expected `A` to be on the right side of `--`")?;

  stderr(&parser, &["--"], "expected `A`, pass `--help` for usage information")
}

#[test]
fn non_strictly_positional() -> Result<(), impl Debug> {
  let parser = positional::<String>("A").non_strict().to_options();

  parses(&parser, &["a"], "a".to_owned())?;

  stderr(&parser, &["--", "a"], "expected `A` to be on the left side of `--`")?;

  stderr(&parser, &["--"], "expected `A`, pass `--help` for usage information")
}
