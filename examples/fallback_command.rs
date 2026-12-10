//! Parse some commands manually or collect anything else as
//! for manual parsing

use std::ffi::OsString;
use std::io;
use std::io::Write as _;
use std::process::ExitCode;

use bpaf::Bpaf;

#[derive(Debug, Clone, Bpaf)]
#[bpaf(options)]
/// Program with external commands
enum Commands {
  #[bpaf(command)]
  /// Build something
  Build {
    /// Optimization level
    opt: u32,
  },
  /// Everything else
  Fallback(#[bpaf(external(fallback), hide)] Fallback),
}

#[derive(Debug, Clone, Bpaf)]
/// Unknown command
struct Fallback {
  #[bpaf(positional("COMMAND"))]
  /// Command name
  name: String,

  #[bpaf(any("ARG", Some))]
  /// Command arguments
  args: Vec<OsString>,
}

fn main() -> ExitCode {
  commands().run_with(|command| match command {
    Commands::Build {
      opt,
    } => writeln!(io::stdout(), "build with optimization level {opt}"),
    Commands::Fallback(external) => writeln!(io::stdout(), "call {} with {} arguments", external.name, external.args.len()),
  })
}
