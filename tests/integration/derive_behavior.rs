//! Behavioral coverage for the `#[derive(Bpaf)]` macro.
//!
//! Unlike the token-level snapshot tests inside `bpaf_derive`, these assert the *runtime* behavior
//! of the generated parsers (parse results, fallbacks, command dispatch, adjacency) through
//! `run_inner`, so they survive incidental changes to the emitted token shape and document what the
//! derive is actually expected to do.

use std::fmt::Debug;

use bpaf::Bpaf;
use bpaf::Parser as _;

use super::parses;
use super::stderr;
use super::stdout;

#[test]
fn switch_and_argument() -> Result<(), impl Debug> {
  #[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
  #[bpaf(options)]
  struct Basic {
    /// be loud
    verbose: bool,
    /// who to greet
    name:    String,
  }

  let parser = basic();

  parses(&parser, &["--name", "Bob"], Basic {
    verbose: false,
    name:    "Bob".to_owned(),
  })?;
  parses(&parser, &["--verbose", "--name", "Alice"], Basic {
    verbose: true,
    name:    "Alice".to_owned(),
  })?;

  // a required argument with no value is an error
  stderr(&parser, &[], "expected `--name=ARG`, pass `--help` for usage information")
}

#[test]
fn optional_and_many_are_implicit() -> Result<(), impl Debug> {
  #[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
  #[bpaf(options)]
  struct Coll {
    #[bpaf(long("item"))]
    items: Vec<String>,
    maybe: Option<u32>,
  }

  let parser = coll();

  parses(&parser, &[], Coll {
    items: Vec::new(),
    maybe: None,
  })?;
  parses(&parser, &["--item", "a", "--item", "b", "--maybe", "5"], Coll {
    items: vec!["a".to_owned(), "b".to_owned()],
    maybe: Some(5),
  })
}

#[test]
fn positional_tuple_struct() -> Result<(), impl Debug> {
  #[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
  #[bpaf(options)]
  struct Pos(#[bpaf(positional("FILE"))] String);

  let parser = pos();
  parses(&parser, &["hello.txt"], Pos("hello.txt".to_owned()))?;
  stderr(&parser, &[], "expected `FILE`, pass `--help` for usage information")
}

#[test]
fn metavar_is_explicit_when_given() -> Result<(), impl Debug> {
  #[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
  #[bpaf(options)]
  struct Opts {
    #[bpaf(long, argument("LEVEL"))]
    log: u32,
  }

  stdout(
    &opts(),
    &["--help"],
    "\
Usage: --log=LEVEL

Available options:
        --log=LEVEL
    -h, --help       Prints help information
",
  )?;
  parses(&opts(), &["--log", "4"], Opts {
    log: 4
  })
}

#[test]
fn enum_commands_dispatch() -> Result<(), impl Debug> {
  #[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
  #[bpaf(options)]
  enum Cmd {
    #[bpaf(command)]
    Add(#[bpaf(positional("ITEM"))] String),
    #[bpaf(command)]
    Remove(#[bpaf(positional("ITEM"))] String),
  }

  let parser = cmd();
  parses(&parser, &["add", "milk"], Cmd::Add("milk".to_owned()))?;
  parses(&parser, &["remove", "eggs"], Cmd::Remove("eggs".to_owned()))
}

#[test]
fn external_composition() -> Result<(), impl Debug> {
  #[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
  struct Inner {
    #[bpaf(short)]
    value: u32,
  }

  #[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
  #[bpaf(options)]
  struct Outer {
    #[bpaf(external)]
    inner: Inner,
    #[bpaf(switch)]
    flag:  bool,
  }

  let parser = outer();
  parses(&parser, &["-v", "5"], Outer {
    inner: Inner {
      value: 5
    },
    flag:  false,
  })?;
  parses(&parser, &["-v", "9", "--flag"], Outer {
    inner: Inner {
      value: 9
    },
    flag:  true,
  })
}

#[test]
fn fallback_value() -> Result<(), impl Debug> {
  #[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
  #[bpaf(options)]
  struct Fb {
    #[bpaf(long, fallback(7))]
    level: u32,
  }

  parses(&fb(), &[], Fb {
    level: 7
  })?;
  parses(&fb(), &["--level", "3"], Fb {
    level: 3
  })
}

#[test]
fn guard_rejects_out_of_range() -> Result<(), impl Debug> {
  #[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
  #[bpaf(options)]
  struct Guarded {
    #[bpaf(long, guard(|n| *n < 10, "must be below ten"))]
    n: u32,
  }

  parses(&guarded(), &["--n", "3"], Guarded {
    n: 3
  })?;
  stderr(&guarded(), &["--n", "50"], "`50`: must be below ten")
}

#[test]
fn start_adjacent_block() -> Result<(), impl Debug> {
  // `#[bpaf(start_adjacent)]` is the top-level, left-anchored sibling of `#[bpaf(adjacent)]`:
  // it wraps the whole `construct!` block in `.start_adjacent()`.
  #[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
  #[bpaf(start_adjacent)]
  struct Group {
    #[bpaf(short('a'))]
    start:  (),
    #[bpaf(short('b'))]
    item_b: bool,
    #[bpaf(short('c'))]
    item_c: bool,
  }

  let parser = group().to_options();
  parses(&parser, &["-a", "-b", "-c"], Group {
    start:  (),
    item_b: true,
    item_c: true,
  })?;
  parses(&parser, &["-a"], Group {
    start:  (),
    item_b: false,
    item_c: false,
  })
}
