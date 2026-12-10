//! Help messages of derived parsers.

use std::fmt::Debug;

use bpaf::Bpaf;
use bpaf::Parser as _;

use super::parses;
use super::stdout;

#[test]
fn help_with_default_parse() -> Result<(), impl Debug> {
  #[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
  #[bpaf(options, fallback(Action::CheckConnection))]
  enum Action {
    /// Add a new TODO item
    #[bpaf(command)]
    Add(
      /// Item to track
      #[bpaf(positional("ITEM"))]
      String,
    ),

    /// Test connection to the server
    #[bpaf(command)]
    CheckConnection,
  }

  let parser = action();

  stdout(
    &parser,
    &["add", "--help"],
    "\
Add a new TODO item

Usage: add ITEM

Available positional items:
    ITEM        Item to track

Available options:
    -h, --help  Prints help information
",
  )?;

  parses(&parser, &["add", "milk"], Action::Add("milk".to_owned()))?;

  stdout(
    &parser,
    &["--help"],
    "\
Usage: [COMMAND ...]

Available options:
    -h, --help        Prints help information

Available commands:
    add               Add a new TODO item
    check-connection  Test connection to the server
",
  )
}

#[test]
fn command_and_fallback() -> Result<(), impl Debug> {
  #[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
  enum Action {
    /// Add a new TODO item
    #[bpaf(command)]
    Add(String),

    /// Does nothing
    /// in two lines
    #[bpaf(command)]
    NoAction,
  }

  let parser = action().fallback(Action::NoAction).to_options();

  stdout(
    &parser,
    &["add", "--help"],
    "\
Add a new TODO item

Usage: add ARG

Available options:
    -h, --help  Prints help information
",
  )?;

  parses(&parser, &["add", "milk"], Action::Add("milk".to_owned()))?;

  stdout(
    &parser,
    &["--help"],
    "\
Usage: [COMMAND ...]

Available options:
    -h, --help  Prints help information

Available commands:
    add         Add a new TODO item
    no-action   Does nothing
",
  )
}

#[test]
fn single_unit_command() -> Result<(), impl Debug> {
  #[derive(Bpaf, Debug, Clone, Eq, PartialEq)]
  #[bpaf(command)]
  struct One;

  let parser = one().to_options();
  stdout(
    &parser,
    &["--help"],
    "\
Usage: COMMAND ...

Available options:
    -h, --help  Prints help information

Available commands:
    one
",
  )?;

  parses(&parser, &["one"], One)
}

#[test]
fn pure_optional() -> Result<(), impl Debug> {
  #[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
  #[bpaf(options)]
  struct Opts {
    #[bpaf(pure(Option::default()))]
    foo: Option<Vec<u32>>,
  }

  parses(&opts(), &[], Opts {
    foo: None
  })
}
