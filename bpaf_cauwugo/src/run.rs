//! `cargo run`

use std::env;
use std::ffi::OsString;
use std::process::Command;
use std::sync::OnceLock;

use bpaf::Parser;
use bpaf::construct;
use bpaf::positional;

use crate::CargoArgs;
use crate::metadata::Exec;
use crate::metadata::bpaf_passthough_for;
use crate::opts::parse_runnable;
use crate::shared::CargoOpts;
use crate::shared::Remembered;
use crate::shared::cargo_opts;
use crate::shared::parse_package;
use crate::shared::pass_option;
use crate::shared::remember;
use crate::suggest::SuggestError;
use crate::suggest::Suggestions;
use crate::suggest::child_output;

/// Completion made by a program `cargo run` is about to start
///
/// It is already in the format the shell expects, so it goes there instead of the suggestions.
static PASSTHROUGH: OnceLock<Result<String, SuggestError>> = OnceLock::new();

/// Completion that replaces the one made by `cauwugo`, if there's any
#[must_use]
pub fn passthrough() -> Option<&'static str> {
  PASSTHROUGH.get()?.as_deref().ok()
}

/// Run a program or an example
#[derive(Debug, Clone)]
pub struct Run {
  /// Shared options
  pub cargo_opts: CargoOpts,
  /// Package with the program
  pub package:    Option<&'static str>,
  /// Program to run
  pub runnable:   Exec,
  /// Arguments for the program
  pub args:       Vec<OsString>,
}

impl CargoArgs for Run {
  fn pass_to(&self, args: &mut Vec<OsString>) {
    args.push(OsString::from("run"));
    self.cargo_opts.pass_to(args);
    pass_option(args, "--package", self.package);
    self.runnable.pass_to(args);
    args.push(OsString::from("--"));
    args.extend(self.args.iter().cloned());
  }
}

/// Let the program complete its own arguments
#[allow(
  clippy::single_call_fn,
  reason = "decisions about asking another program for completion don't depend on the parser that needs them"
)]
fn complete_binary_args(input: &[OsString], exec: Option<&Exec>) -> Suggestions {
  if input.is_empty() {
    return vec![("--".to_owned(), Some("proceed to inner app arguments".to_owned()))];
  }

  if !bpaf_passthough_for(exec.map_or("", |target| target.pkg)) {
    return vec![(
      "<ARG>".to_owned(),
      Some("argument completion requires bpaf passthough enabled".to_owned()),
    )];
  }

  let completion = PASSTHROUGH.get_or_init(|| {
    let mut args = vec![OsString::from("run")];
    if let Some(target) = exec {
      target.pass_to(&mut args);
    }
    args.extend(["--quiet", "--"].map(OsString::from));
    // shell puts the output format in front of everything else
    args.extend(env::args_os().nth(1));
    args.extend(input.iter().cloned());
    child_output(Command::new("cargo").args(args))
  });
  match *completion {
    Ok(_) => Vec::new(),
    Err(ref error) => error.explain(),
  }
}

/// Parser for `cargo run`
#[must_use]
#[allow(
  clippy::single_call_fn,
  reason = "package, program and its arguments depend on each other, so this parser is written by hand"
)]
pub fn parse_run() -> impl Parser<Run> {
  let cur_pkg = Remembered::default();
  let cur_exec = Remembered::default();

  let package = remember(parse_package("Package with the target to run"), &cur_pkg);
  let runnable = remember(parse_runnable(&cur_pkg), &cur_exec);

  let args = positional::<OsString>("args")
    .help("Cauwugo will pass arguments after -- to the child process")
    .strict()
    .many()
    .complete(move |input| complete_binary_args(input, cur_exec.get().as_ref()));

  construct!(Run {
      cargo_opts(),
      package,
      runnable,
      args,
  })
  .to_options()
  .descr("Run a binary or example of the local package")
  .command("run")
  .short('r')
}
