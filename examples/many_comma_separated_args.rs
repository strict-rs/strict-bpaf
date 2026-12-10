//! To parse comma separated values it's easier to treat them as strings

use std::io;
use std::io::Write as _;
use std::process::ExitCode;
use std::str::FromStr as _;

use bpaf::Parser as _;
use bpaf::long;

fn main() -> ExitCode {
  // --ports 1,2,3 --ports 4,5   => [1,2,3,4,5]
  let ports = long("ports")
    .help("Comma separated list of ports")
    .argument::<String>("PORTS")
    .parse(|list| list.split(',').map(u16::from_str).collect::<Result<Vec<_>, _>>())
    .many()
    .map(|nested| nested.into_iter().flatten().collect::<Vec<_>>());

  ports
    .to_options()
    .run_with(|numbers| numbers.iter().try_for_each(|port| writeln!(io::stdout(), "port: {port}")))
}
