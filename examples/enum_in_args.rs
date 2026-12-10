//! parsing argument value into enum. You can use crate `strum`'s `EnumString` for this purposes as
//! well

use std::io;
use std::io::Write as _;
use std::process::ExitCode;
use std::str::FromStr;

use bpaf::Parser as _;
use bpaf::long;

/// One of several words
#[derive(Debug, Clone, Copy)]
enum Baz {
  /// `foo`
  Foo,
  /// `bar`
  Bar,
  /// `foobar`
  FooBar,
}

impl FromStr for Baz {
  type Err = &'static str;

  fn from_str(text: &str) -> Result<Self, Self::Err> {
    match text {
      "foo" => Ok(Self::Foo),
      "bar" => Ok(Self::Bar),
      "foobar" => Ok(Self::FooBar),
      _ => Err("Expected foo|bar|foobar"),
    }
  }
}

fn main() -> ExitCode {
  let choice = long("baz")
    .short('b')
    .help("choose between foo, bar or foobar")
    .argument::<Baz>("CMD");

  choice.to_options().run_with(|word| match word {
    Baz::Foo => writeln!(io::stdout(), "just foo"),
    Baz::Bar => writeln!(io::stdout(), "just bar"),
    Baz::FooBar => writeln!(io::stdout(), "both foo and bar"),
  })
}
