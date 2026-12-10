//! This example shows how to use shell completion to ask for
//! a file with one of two extensions. If you want to specify just one
//! extension having it as something like "*.rs" is good enough

use std::io;
use std::io::Write as _;
use std::path::PathBuf;
use std::process::ExitCode;

use bpaf::Parser as _;
use bpaf::ShellComp;
use bpaf::positional;

fn main() -> ExitCode {
  let parser = positional::<PathBuf>("FILE")
    .complete_shell(&ShellComp::File {
      mask: Some("*.(md|toml)")
    })
    .many()
    .to_options();

  parser.run_with(|files| files.iter().try_for_each(|file| writeln!(io::stdout(), "{}", file.display())))
}
