//! `git.rs` serves as a demonstration of how to use subcommands,
//! as well as a demonstration of adding documentation to subcommands.
//!
//! Note, this "fetch" command uses fallback to inner description to get the help message, "add"
//! uses explicit override with the same value.

use std::io;
use std::io::Write as _;
use std::path::PathBuf;
use std::process::ExitCode;

use bpaf::Parser;
use bpaf::construct;
use bpaf::long;
use bpaf::positional;
use bpaf::short;

/// Commands of this program
#[derive(Debug, Clone)]
enum Opt {
  /// Get changes
  Fetch {
    /// Only pretend
    dry_run:    bool,
    /// From every remote
    all:        bool,
    /// From this remote
    repository: String,
  },
  /// Track changes
  Add {
    /// Ask about every change
    interactive: bool,
    /// Every file
    all:         bool,
    /// Those files
    files:       Vec<PathBuf>,
  },
}

/// Both commands accept it
fn all() -> impl Parser<bool> {
  long("all").switch()
}

fn main() -> ExitCode {
  let dry_run = long("dry_run").switch();
  let repository = positional::<String>("SRC").fallback("origin".to_owned());
  let fetch = construct!(Opt::Fetch { dry_run, all(), repository })
    .to_options()
    .descr("fetches branches from remote repository");

  let fetch_cmd = fetch.command("fetch");

  let interactive = short('i').switch();
  let files = positional::<PathBuf>("FILE").many();
  let add = construct!(Opt::Add { interactive, all(), files })
    .to_options()
    .descr("add files to the staging area");

  let add_cmd = add.command("add").help("add files to the staging area");

  construct!([fetch_cmd, add_cmd])
    .to_options()
    .descr("The stupid content tracker")
    .run_with(|command| match command {
      Opt::Fetch {
        dry_run: pretend,
        all: everything,
        repository: remote,
      } => writeln!(io::stdout(), "fetch {remote}: all={everything}, dry_run={pretend}"),
      Opt::Add {
        interactive: ask,
        all: everything,
        files: paths,
      } => writeln!(io::stdout(), "add {} files: all={everything}, interactive={ask}", paths.len()),
    })
}
