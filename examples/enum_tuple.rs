//! How to extract subcommands' args into external structs.

use std::io;
use std::io::Write as _;
use std::process::ExitCode;

use bpaf::Parser as _;
use bpaf::construct;
use bpaf::short;

/// Arguments of the `foo` command
#[derive(Debug, Clone)]
struct Foo {
  /// Optional bar
  name: Option<String>,
}

/// Commands of this program
#[derive(Debug, Clone)]
enum Command {
  /// Do foo
  Foo(Foo),
}

fn main() -> ExitCode {
  let name = short('b')
    .long("bar")
    .help("some bar command")
    .argument::<String>("BAR")
    .optional();

  let bar_cmd = construct!(Foo {
    name
  })
  .to_options()
  .descr("This command will try to do foo given a bar argument");

  bar_cmd
    .command("foo")
    .help("command for doing foo")
    .map(Command::Foo)
    .to_options()
    .run_with(|command| match command {
      Command::Foo(Foo {
        name: Some(bar_name),
      }) => writeln!(io::stdout(), "foo with {bar_name}"),
      Command::Foo(Foo {
        name: None,
      }) => writeln!(io::stdout(), "foo without a bar"),
    })
}
