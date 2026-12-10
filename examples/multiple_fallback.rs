//! Multi level fallback example:
//!
//! Fallback to one of several values
//! - the command line argument
//! - the environmental variable
//! - the config file
//! - the hard-coded default

use std::io;
use std::io::Write as _;
use std::process::ExitCode;

use bpaf::Parser as _;
use bpaf::construct;
use bpaf::long;

/// Configuration of this program
#[derive(Clone, Copy, Debug)]
struct Config {
  /// Small number
  field1: u32,
  /// Big number
  field2: u64,
}

/// Here this is a constant but it can be [`LazyLock`](std::sync::LazyLock)
/// that reads the config and deals with substituting missing values with defaults
const DEFAULT_CONFIG: Config = Config {
  field1: 42, field2: 10
};

fn main() -> ExitCode {
  let field1 = long("field1")
    .env("FIELD1")
    .help("Field 1")
    .argument::<u32>("ARG")
    .fallback(DEFAULT_CONFIG.field1);
  let field2 = long("field2")
    .env("FIELD2")
    .help("Field 2")
    .argument::<u64>("ARG")
    .fallback(DEFAULT_CONFIG.field2);

  let parser = construct!(Config {
    field1,
    field2
  });

  parser.to_options().run_with(|config| {
    // At this point if you get config - it should be taken from one of
    // - the command line argument
    // - the environmental variable
    // - the config file
    // - the hard-coded default (from config parser)
    writeln!(io::stdout(), "field1: {}, field2: {}", config.field1, config.field2)
  })
}
