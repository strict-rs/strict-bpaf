//! Consume a named argument with fallback to environment variable

use std::io;
use std::io::Write as _;
use std::process::ExitCode;

use bpaf::Parser as _;
use bpaf::long;

fn main() -> ExitCode {
  let access_key = long("key")
    .env("ACCESS_KEY")
    .help("access key to use")
    .argument::<String>("KEY");

  access_key.to_options().run_with(|key| writeln!(io::stdout(), "key: {key}"))
}
