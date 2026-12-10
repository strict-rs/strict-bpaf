//! Non derive version for positional arguments

use std::io;
use std::io::Write as _;
use std::path::PathBuf;
use std::process::ExitCode;

use bpaf::Parser as _;
use bpaf::construct;
use bpaf::long;
use bpaf::positional;

/// Files with a number
#[derive(Debug, Clone)]
struct Options {
  /// Comes from a named argument
  mystery: u32,
  /// Positional arguments
  files:   Vec<PathBuf>,
}

fn main() -> ExitCode {
  let mystery = long("value").help("Mysterious value").argument::<u32>("VAL").fallback(42);
  let files = positional::<PathBuf>("FILE").many();
  let parser = construct!(Options {
    mystery,
    files
  });

  parser
    .to_options()
    .run_with(|opts| writeln!(io::stdout(), "value: {}, files: {}", opts.mystery, opts.files.len()))
}
