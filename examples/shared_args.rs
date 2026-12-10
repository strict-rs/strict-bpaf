//! It is possible to have shared args returned alongside a subcommand

use std::io;
use std::io::Write as _;
use std::process::ExitCode;

use bpaf::Bpaf;
use bpaf::Parser;
use bpaf::construct;
use bpaf::positional;

#[derive(Debug, Clone, Copy, Bpaf)]
#[bpaf(ignore_rustdoc)]
/// Parameters of the `action` command
struct Action {
  /// Print more things
  verbose: bool,
  /// Number to use
  number:  u32,
}

#[derive(Debug, Clone, Copy, Bpaf)]
#[bpaf(ignore_rustdoc)]
/// Parameters of the `build` command
struct Build {
  /// Print more things
  verbose: bool,
}

/// Commands of this program
#[derive(Debug, Clone, Copy)]
enum Command {
  /// `action`
  Action(Action),
  /// `build`
  Build(Build),
}

/// Arguments every command takes
fn shared() -> impl Parser<Vec<String>> {
  positional("ARG").many()
}

fn main() -> ExitCode {
  let action_args = action().map(Command::Action);
  let action_cmd = construct!(action_args, shared()).to_options().command("action");
  let build_args = build().map(Command::Build);
  let build_cmd = construct!(build_args, shared()).to_options().command("build");

  construct!([action_cmd, build_cmd])
    .to_options()
    .run_with(|(command, args)| match command {
      Command::Action(Action {
        verbose,
        number,
      }) => writeln!(io::stdout(), "action: verbose={verbose}, number={number}, args={}", args.join(" ")),
      Command::Build(Build {
        verbose,
      }) => writeln!(io::stdout(), "build: verbose={verbose}, args={}", args.join(" ")),
    })
}
