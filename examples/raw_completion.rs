//! This example shows how to complete a value with code written for a specific shell, here it is
//! a list of users

use std::io;
use std::io::Write as _;
use std::process::ExitCode;

use bpaf::Parser as _;
use bpaf::RawShellComp;
use bpaf::ShellComp;
use bpaf::long;

/// Names of users, every shell has its own way to get them
static USERS: RawShellComp = RawShellComp {
  bash:   r#"COMPREPLY+=( $(compgen -u -- "${COMP_WORDS[COMP_CWORD]}") )"#,
  zsh:    "_users",
  fish:   "__fish_complete_users",
  elvish: "use str; each {|line| str:split : $line | take 1 } < /etc/passwd",
};

fn main() -> ExitCode {
  long("owner")
    .help("User to look for")
    .argument::<String>("USER")
    .complete_shell(&ShellComp::Raw(&USERS))
    .to_options()
    .run_with(|owner| writeln!(io::stdout(), "{owner}"))
}
