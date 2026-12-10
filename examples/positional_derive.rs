//! Derive for struct with named values that uses positional argument

use std::io;
use std::io::Write as _;
use std::path::PathBuf;
use std::process::ExitCode;

use bpaf::Bpaf;

#[derive(Debug, Clone, Bpaf)]
#[bpaf(options)]
/// Files with a number
struct Options {
  /// Mysterious value
  #[bpaf(long("value"), argument("VAL"), fallback(42))]
  mystery: u32,
  /// Files to process
  #[bpaf(positional("FILE"))]
  files:   Vec<PathBuf>,
}

fn main() -> ExitCode {
  options().run_with(|opts| writeln!(io::stdout(), "value: {}, files: {}", opts.mystery, opts.files.len()))
}
