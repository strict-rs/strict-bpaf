//! A simple combinatoric parser with extra metainformation attached, see --help

use std::io;
use std::io::Write as _;
use std::process::ExitCode;

use bpaf::Parser as _;
use bpaf::construct;
use bpaf::short;

/// Options of this program
#[derive(Debug, Copy, Clone)]
struct Out {
  /// Rectangle to measure
  rect:    Option<Rect>,
  /// Print computation steps
  verbose: bool,
}

/// Rectangle
#[derive(Debug, Copy, Clone)]
struct Rect {
  /// Size of one side
  width:  usize,
  /// Size of the other side
  height: usize,
}

fn main() -> ExitCode {
  let width = short('w').long("width").help("Width of the rectangle").argument::<usize>("PX");

  let height = short('h')
    .long("height")
    .help("Height of the rectangle")
    .argument::<usize>("PX");

  let rect = construct!(Rect {
    width,
    height
  })
  .group_help("Rectangle is defined by width and height in meters")
  .optional();

  let verbose = short('v').long("verbose").help("Print computation steps").switch();

  construct!(Out {
    verbose,
    rect
  })
  .to_options()
  .descr("This program calculates rectangle's area")
  .header("vvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvv")
  .footer("^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^")
  .run_with(|opts| {
    let Some(Rect {
      width: side,
      height: other_side,
    }) = opts.rect
    else {
      return Ok(());
    };
    let mut stdout = io::stdout().lock();
    if opts.verbose {
      writeln!(stdout, "{side} * {other_side} =")?;
    }
    match side.checked_mul(other_side) {
      Some(area) => writeln!(stdout, "{area}"),
      None => writeln!(stdout, "too big to measure"),
    }
  })
}
