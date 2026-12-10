//! Numeric flags similar to zip compression levels, accepts -1 to -9, produces usize

use std::io;
use std::io::Write as _;
use std::process::ExitCode;

use bpaf::Parser as _;
use bpaf::any;
use bpaf::doc::Style;

fn main() -> ExitCode {
  let compression = any::<isize, _, _>("COMP", |level| (-9..=-1).contains(&level).then(|| level.unsigned_abs()))
    .metavar(&[("-1", Style::Literal), (" to ", Style::Text), ("-9", Style::Literal)])
    .help("Compression level")
    .anywhere();

  compression
    .to_options()
    .run_with(|level| writeln!(io::stdout(), "compression level: {level}"))
}
