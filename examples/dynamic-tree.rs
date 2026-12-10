//! This example constructs dynamic command tree from a structure

use std::io;
use std::io::Write as _;
use std::process::ExitCode;

use bpaf::Parser;
use bpaf::choice;
use bpaf::pure;

/// Part of a command tree
#[derive(Debug, Clone)]
enum Cog {
  /// Runs a shell command
  Command {
    /// Description for `--help`
    help:      &'static str,
    /// Command name
    name:      &'static str,
    /// Shell command to run
    operation: &'static str,
  },
  /// Contains more commands
  Group {
    /// Command name
    name:   &'static str,
    /// Description for `--help`
    help:   &'static str,
    /// Commands inside
    nested: Vec<Self>,
  },
}

/// Turn a structure into a parser
fn make_parser(cog: &Cog) -> Box<dyn Parser<&'static str>> {
  match *cog {
    Cog::Command {
      help,
      name,
      operation,
    } => pure(operation).to_options().descr(help).command(name).boxed(),
    Cog::Group {
      name,
      help,
      ref nested,
    } => {
      // parsers don't borrow from the structure
      let parsers = nested.iter().map(make_parser).collect::<Vec<_>>();
      choice(parsers).to_options().descr(help).command(name).boxed()
    }
  }
}

fn main() -> ExitCode {
  let echo1 = Cog::Command {
    help:      "First echo command",
    name:      "echoCommand",
    operation: "echo 'some text'",
  };
  let echo2 = Cog::Command {
    help:      "Second echo command",
    name:      "anotherEchoCmd",
    operation: "echo 'another text'",
  };
  let sleep = Cog::Command {
    name:      "sleepCommand",
    help:      "sleep for a bit",
    operation: "sleep 5",
  };
  let group = Cog::Group {
    name:   "commandGroup",
    help:   "contains a single sleep",
    nested: vec![sleep],
  };
  let config = Cog::Group {
    name:   "commands",
    help:   "contains all the commands, can be flattened with choice but effort :)",
    nested: vec![echo1, echo2, group],
  };

  make_parser(&config)
    .to_options()
    .run_with(|command| writeln!(io::stdout(), "{command}"))
}
