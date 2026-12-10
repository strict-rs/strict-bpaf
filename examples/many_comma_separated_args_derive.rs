//! To parse comma separated values it's easier to treat them as strings

use std::io;
use std::io::Write as _;
use std::process::ExitCode;
use std::str::FromStr as _;

use bpaf::Bpaf;
use bpaf::Parser as _;

#[derive(Debug, Clone, Bpaf)]
/// Program that listens on several ports
struct Opts {
  #[bpaf(
    long,
    argument::<String>("PORTS"),
    parse(|list| list.split(',').map(u16::from_str).collect::<Result<Vec<_>, _>>()),
    many,
    map(|nested| nested.into_iter().flatten().collect())
  )]
  /// Comma separated list of ports
  ports: Vec<u16>,
}

fn main() -> ExitCode {
  opts()
    .to_options()
    .run_with(|parsed| parsed.ports.iter().try_for_each(|port| writeln!(io::stdout(), "port: {port}")))
}
