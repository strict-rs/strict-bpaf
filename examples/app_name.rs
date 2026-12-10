//! You can use the name of the program as it was started by a user

use std::io;
use std::io::Write as _;
use std::process::ExitCode;

use bpaf::Parser as _;
use bpaf::appname;
use bpaf::construct;
use bpaf::short;

fn main() -> ExitCode {
  let user = short('u')
    .long("user")
    .help("Specify user name")
    // you can specify exact type argument should produce
    // for as long as it implements `FromStr`
    .argument::<String>("NAME");

  construct!(user, appname())
    .to_options()
    .run_with(|(name, app)| writeln!(io::stdout(), "user: {name}\nappname: {app}"))
}
