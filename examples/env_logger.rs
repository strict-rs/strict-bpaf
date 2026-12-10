//! convert verbosty level from count of -v flags into enum from a logger crate of your choice

use std::io;
use std::io::Write as _;
use std::process::ExitCode;

use bpaf::Bpaf;
use bpaf::Parser;
use bpaf::short;

// generally you'd use this from the log crate itself
/// Messages to show
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum LevelFilter {
  /// Nothing
  Off,
  /// Errors
  Error,
  /// Everything above and warnings
  Warn,
  /// Everything above and information
  Info,
  /// Everything above and debugging details
  Debug,
  /// Everything
  Trace,
}

#[derive(Debug, Clone, Copy, Bpaf)]
#[bpaf(options)]
/// Program that logs things
struct Options {
  #[bpaf(external)]
  /// Messages to show
  verbose: LevelFilter,
  /// number of potatoes
  #[bpaf(fallback(3))]
  potato:  usize,
}

/// Count -v flags
#[allow(
  clippy::single_call_fn,
  reason = "conversion from a number of flags to a level is the part to copy into a real program"
)]
fn verbose() -> impl Parser<LevelFilter> {
  short('v')
    .help("Verbosity level, use multiple times for more verbosity")
    .req_flag(())
    .count()
    .map(|count| match count {
      0 => LevelFilter::Off,
      1 => LevelFilter::Error,
      2 => LevelFilter::Warn,
      3 => LevelFilter::Info,
      4 => LevelFilter::Debug,
      _ => LevelFilter::Trace,
    })
}

fn main() -> ExitCode {
  options().run_with(|opts| {
    let mut stdout = io::stdout().lock();
    if opts.verbose >= LevelFilter::Info {
      writeln!(stdout, "about to count potatoes")?;
    }
    writeln!(stdout, "potatoes: {}", opts.potato)
  })
}
