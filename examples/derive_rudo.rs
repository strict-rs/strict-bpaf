//! parser inspired by <https://github.com/hood/rudo/blob/e448942b752c56dd2be2e2bb5026ced45e215ed6/src/main.rs>

use std::io;
use std::io::Write as _;
use std::process::ExitCode;

use bpaf::Bpaf;

#[derive(Debug, Clone, Bpaf)]
#[bpaf(options)]
/// Simple task list
struct Options {
  /// help
  #[bpaf(external, fallback(Action::List))]
  action: Action,
}

#[derive(Debug, Clone, Bpaf)]
/// What to do with tasks
enum Action {
  /// Add a new TODO item
  #[bpaf(command)]
  Add(String),

  /// Mark nth item as done
  #[bpaf(command)]
  Mark(usize),

  /// Read nth item
  #[bpaf(command)]
  Read(usize),

  /// Lists everything
  // name argument for command is optional
  #[bpaf(command("list"))]
  List,
}

fn main() -> ExitCode {
  options().run_with(|opts| match opts.action {
    Action::Add(task) => writeln!(io::stdout(), "add: {task}"),
    Action::Mark(position) => writeln!(io::stdout(), "mark: {position}"),
    Action::Read(position) => writeln!(io::stdout(), "read: {position}"),
    Action::List => writeln!(io::stdout(), "list"),
  })
}
