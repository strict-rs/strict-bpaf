//! deriving for tri-state enabled/disabled/undecided switch, combinatoric version would use
//! combination of `req_flag` and `construct!([on, off])`

use std::io;
use std::io::Write as _;
use std::process::ExitCode;

use bpaf::Bpaf;

// By default bpaf tries to parse booleans as flags, do something smart
// about Strings and file names and handles Option/Vec.
// Everything else is handled as a textual named argument.
#[derive(Debug, Clone, Copy, Bpaf)]
#[bpaf(options, fallback(Opts::Undecided))]
/// Tri-state switch
enum Opts {
  /// enabled
  On,
  /// disabled
  Off,
  /// undecided
  #[bpaf(skip)]
  Undecided,
}

fn main() -> ExitCode {
  opts().run_with(|choice| match choice {
    Opts::On => writeln!(io::stdout(), "on"),
    Opts::Off => writeln!(io::stdout(), "off"),
    Opts::Undecided => writeln!(io::stdout(), "undecided"),
  })
}
