//! How to require presence of at least N values,
//!
//! This program accepts "-f -f -f" or "-fffff" but not "-f"

use std::io;
use std::io::Write as _;
use std::process::ExitCode;

use bpaf::Parser as _;
use bpaf::short;

fn main() -> ExitCode {
  short('f')
    .req_flag(())
    .many()
    .guard(|flags| flags.len() >= 2, "at least two arguments are required")
    .to_options()
    .run_with(|flags| writeln!(io::stdout(), "-f is used {} times", flags.len()))
}
