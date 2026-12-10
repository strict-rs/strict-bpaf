//! `--help` output customizations
//!
//! help header, help footer, a short description and a custom usage line

use std::io;
use std::io::Write as _;
use std::process::ExitCode;

use bpaf::Doc;
use bpaf::Parser as _;
use bpaf::short;

fn main() -> ExitCode {
  short('d')
    .help("Release the dragon")
    .switch()
    .to_options()
    .descr("I am a program and I do things")
    .header("Sometimes they even work.")
    .footer("Beware `-d`, dragons be here")
    .with_usage(|doc| {
      let mut usage = Doc::default();
      usage.emphasis("You can call it with following flags:");
      usage.text(" ");
      usage.doc(&doc);
      usage
    })
    .run_with(|released| writeln!(io::stdout(), "dragon released: {released}"))
}
