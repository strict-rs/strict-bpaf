//! A somewhat comprehensive example of a typical `bpaf` usage.
//! Since those can be functions - order doesn't really matter

use std::io;
use std::io::Write as _;
use std::path::PathBuf;
use std::process::ExitCode;

use bpaf::Parser;
use bpaf::construct;
use bpaf::short;

fn main() -> ExitCode {
  // a tuple contains values in the same order
  let parser = construct!(debug(), verbose(), speed(), output(), nb_cars(), files_to_process());

  parser
    .to_options()
    .run_with(|(debugging, verbosity, how_fast, target, cars, files)| {
      let mut stdout = io::stdout().lock();
      writeln!(stdout, "debug: {debugging}, verbosity: {verbosity}")?;
      writeln!(stdout, "{cars} cars with speed {how_fast}")?;
      files
        .iter()
        .try_for_each(|file| writeln!(stdout, "{} -> {}", file.display(), target.display()))
    })
}

/// A flag, true if used in the command line. Can be required, this one is optional
#[allow(
  clippy::single_call_fn,
  reason = "the example shows that a parser can be defined after the place that uses it"
)]
fn debug() -> impl Parser<bool> {
  short('d').long("debug").help("Activate debug mode").switch()
}

/// number of occurrences of the v/verbose flag capped at 3
#[allow(
  clippy::single_call_fn,
  reason = "a parser with several steps is a typical candidate for a function of its own"
)]
fn verbose() -> impl Parser<usize> {
  short('v')
    .long("verbose")
    .help("Increase the verbosity\nYou can specify it up to 3 times\neither as -v -v -v or as -vvv")
    .req_flag(())
    .count()
    .guard(|count| *count <= 3, "It doesn't get any more verbose than this")
}

/// an argument, parsed and with default value
#[allow(
  clippy::single_call_fn,
  reason = "a function gives the default value of an argument a place to live next to its name"
)]
fn speed() -> impl Parser<f64> {
  short('s')
    .long("speed")
    .help("Set speed")
    .argument::<f64>("SPEED")
    .fallback(42.0)
}

/// a required argument
#[allow(
  clippy::single_call_fn,
  reason = "a return type makes it clear that this argument is required, unlike the one above"
)]
fn output() -> impl Parser<PathBuf> {
  short('o').long("output").help("output file").argument::<PathBuf>("OUTPUT")
}

/// no magical name transmogrifications.
#[allow(
  clippy::single_call_fn,
  reason = "name of the function doesn't have to match the name users see, here it uses an underscore"
)]
fn nb_cars() -> impl Parser<u32> {
  short('n').long("nb-cars").argument::<u32>("N")
}

/// multiple arguments of the same type
#[allow(
  clippy::single_call_fn,
  reason = "the signature tells that this parser collects every file, `construct!` shows only the name"
)]
fn files_to_process() -> impl Parser<Vec<PathBuf>> {
  short('f')
    .long("file")
    .help("File to process")
    .argument::<PathBuf>("FILE")
    .many()
}
