//! When implementing a cargo subcommand parser needs to be able to skip the first argument which
//! is always the same as the executable name. For this example executable name is `cargo-cmd` so
//! first argument would be `cmd`. A way to support both cases - when it's present and it's absent
//! would be to use a combination of `literal`, `optional` and `hide`.
//! `bpaf` also provides a helper `cargo_helper` that does exactly this.

use std::io;
use std::io::Write as _;
use std::process::ExitCode;

use bpaf::Parser as _;
use bpaf::construct;
use bpaf::literal;
use bpaf::short;

/// Size of a window
#[derive(Debug, Clone, Copy)]
struct Opts {
  /// Number of columns
  width:  usize,
  /// Number of lines
  height: usize,
}

fn main() -> ExitCode {
  // defining a parser in a usual way
  let width = short('w').argument::<usize>("WIDTH").fallback(10);
  let height = short('h').argument::<usize>("HEIGHT").fallback(10);
  let parser = construct!(Opts {
    width,
    height
  });

  let cmd = literal("cmd").optional().hide();
  let combined_parser = construct!(cmd, parser).map(|(_, opts)| opts);

  combined_parser
    .to_options()
    .run_with(|opts| writeln!(io::stdout(), "{}x{}", opts.width, opts.height))
}
