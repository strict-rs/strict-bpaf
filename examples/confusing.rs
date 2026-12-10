//! You can do potentially confusing things if you really-really have to :)

// I want something like this ./binary --arg1 "stuff" subcommand --arg2 "stuff" I want arg1
// to be at "top level" because it will be used by many sub commands and be mandatory almost always
// unless arg2 is passed to the subcommand.

// In practice it would be ./binary --token "token" create --org "org" and ./binary create
// --example where the last case wouldn't need the token because we aren't doing any api calls.

use std::io;
use std::io::Write as _;
use std::process::ExitCode;

use bpaf::Parser as _;
use bpaf::construct;
use bpaf::long;
use bpaf::positional;
use bpaf::pure;

/// this datatype is intended for program consumption, string field in complex commands
/// is a shared top level argument
#[derive(Debug, Clone)]
enum Command {
  /// Works without a token
  Simple,
  /// Token and a big number
  Complex1(String, i32),
  /// Token and a small number
  Complex2(String, i16),
}

/// this datatype is just an intermediate representation,
/// it exists only to ensure that the final type (Command) can be used without unwraps
#[derive(Debug, Clone, Copy)]
enum PreCommand {
  /// Works without a token
  Simple,
  /// Needs a token
  Complex1(i32),
  /// Needs a token too
  Complex2(i16),
}

fn main() -> ExitCode {
  let shared_token = long("token")
    .help("Token used for complex commands")
    .argument::<String>("TOKEN")
    .optional();

  // start with defining 3 commands: simple, complex1 and complex2
  let simple_parser = pure(PreCommand::Simple).to_options();
  let simple = simple_parser.command("simple");

  let big_number = positional::<i32>("ARG");
  let complex1 = construct!(PreCommand::Complex1(big_number))
    .to_options()
    .descr("This is complex command 1")
    .command("complex1");

  let small_number = positional::<i16>("ARG");
  let complex2 = construct!(PreCommand::Complex2(small_number))
    .to_options()
    .descr("This is complex command 2")
    .command("complex2");

  // compose then to accept any of those
  let preparser = construct!([simple, complex1, complex2]);

  // make a parser that accepts optional token and one of incomplete commands
  // then create complete command or fail
  let parser = construct!(shared_token, preparser).parse(|parsed| match parsed {
    (_, PreCommand::Simple) => Ok(Command::Simple),
    (Some(token), PreCommand::Complex1(arg)) => Ok(Command::Complex1(token, arg)),
    (Some(token), PreCommand::Complex2(arg)) => Ok(Command::Complex2(token, arg)),
    (None, PreCommand::Complex1(_) | PreCommand::Complex2(_)) => Err("You must specify token to use with --token"),
  });

  parser.to_options().run_with(|command| match command {
    Command::Simple => writeln!(io::stdout(), "simple"),
    Command::Complex1(token, arg) => writeln!(io::stdout(), "complex1: token={token}, arg={arg}"),
    Command::Complex2(token, arg) => writeln!(io::stdout(), "complex2: token={token}, arg={arg}"),
  })
}
