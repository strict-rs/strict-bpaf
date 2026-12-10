//! pretty basic derive example with external function

use std::io;
use std::io::Write as _;
use std::path::PathBuf;
use std::process::ExitCode;

use bpaf::Bpaf;
use bpaf::Parser;
use bpaf::short;

#[derive(Debug, Clone, Bpaf)]
#[bpaf(options, version)]
/// Program that processes files
struct Opts {
  /// Activate debug mode
  #[bpaf(short, long)]
  debug:   bool,
  /// this comment is ignored
  #[bpaf(external(verbose))]
  verbose: usize,
  /// Set speed
  #[bpaf(argument("SPEED"), fallback(42.0))]
  speed:   f64,
  /// Output file
  output:  PathBuf,

  /// Number of cars to use
  #[bpaf(guard(|count| *count > 0, "must be positive"), fallback(1))]
  nb_cars:          u32,
  /// Files with more cars
  files_to_process: Vec<PathBuf>,
}

/// number of occurrences of the v/verbose flag capped at 3
#[allow(
  clippy::single_call_fn,
  reason = "this function is the external parser the example is about"
)]
fn verbose() -> impl Parser<usize> {
  short('v')
    .long("verbose")
    .help("Increase the verbosity\nYou can specify it up to 3 times\neither as -v -v -v or as -vvv")
    .req_flag(())
    .many()
    .map(|flags| flags.len())
    .guard(|count| *count <= 3, "It doesn't get any more verbose than this")
}

fn main() -> ExitCode {
  opts().run_with(|parsed| {
    let mut stdout = io::stdout().lock();
    writeln!(stdout, "debug: {}, verbosity: {}", parsed.debug, parsed.verbose)?;
    writeln!(stdout, "{} cars with speed {}", parsed.nb_cars, parsed.speed)?;
    let mut files = parsed.files_to_process.iter();
    files.try_for_each(|file| writeln!(stdout, "{} -> {}", file.display(), parsed.output.display()))
  })
}
