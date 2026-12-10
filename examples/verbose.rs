//! Several ways of creating more fancier flags from primitive components
//! In practice for "verbose" you'd use a builder pattern and define the variable only once, for
//! trim on/off you need to define the variables but they can be in a local scope with {}

use std::io;
use std::io::Write as _;
use std::process::ExitCode;

use bpaf::Parser as _;
use bpaf::construct;
use bpaf::long;
use bpaf::short;

/// What to do with whitespace
#[derive(Debug, Clone, Copy)]
enum Trim {
  /// Remove it
  On,
  /// Keep it
  Off,
}

fn main() -> ExitCode {
  // program takes one or more -v or --verbose flags, more flags = higher verbosity.
  // parser handles number and produces a single flag.
  //
  // let's create it without using any single purpose magical functions

  // Let's start by creating a simple parser that handles a single -v / --verbose
  // and fails otherwise;
  let single = short('v').long("verbose").req_flag(());

  // Try to apply the inner parser as many times as it succeeds, return the number
  let counted = single.count();

  // And add a simple sanity checker.
  // By this time when this parser succeeds - it will contain verbosity in 0..3 range, inclusive.
  let verbose = counted.guard(|count| *count <= 3, "it doesn't get any more verbose than 3");

  // program takes --trim or --no-trim flag, but not both at once. If none is given -
  // fallback value is to disable trimming. Trim enum is set accordingly

  // this flag succeeds iff --no-trim is given and produces Trim::Off
  let trim_off = long("no-trim").req_flag(Trim::Off);

  // this flag handles two remaining cases: --trim is given (Trim::On) and fallback (Trim::Off)
  let trim_on = long("trim").flag(Trim::On, Trim::Off);

  // combination of previous two.
  // if trim_off succeeds - trim_on never runs, otherwise trim_on tries to handle the remaining
  // case before falling back to Trim::Off.
  // If both --trim and --no-trim are given trim_off succeeds, trim_on never runs and --trim
  // remains unused - parser fails
  let trim = construct!([trim_off, trim_on]);

  construct!(verbose, trim)
    .to_options()
    .run_with(|(verbosity, whitespace)| match whitespace {
      Trim::On => writeln!(io::stdout(), "verbosity {verbosity}, trim whitespace"),
      Trim::Off => writeln!(io::stdout(), "verbosity {verbosity}, keep whitespace"),
    })
}
