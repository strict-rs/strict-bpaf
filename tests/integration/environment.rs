//! Values that come from environment variables.
//!
//! Tests share one process, so a variable is only ever set for a child process that runs a single
//! ignored test.

use std::ffi::OsString;
use std::fmt::Debug;

use bpaf::OptionParser;
use bpaf::Parser as _;
use bpaf::construct;
use bpaf::env;
use bpaf::long;
use bpaf::short;
use strict_standard::EnvironmentChange;
use strict_test_support::ensure_that;

use super::ChildFailure;
use super::parses;
use super::run_child;
use super::stderr;
use super::stdout;

/// Variable only child processes have
const VARIABLE: &str = "BPAF_SECRET_API_KEY";

/// Value of [`VARIABLE`]
const SECRET: &str = "top s3cr3t";

/// Run an ignored test with [`VARIABLE`] set to [`SECRET`]
fn with_variable(test_path: &str) -> Result<(), ChildFailure> {
  run_child(test_path, |request| {
    request.environment.push(EnvironmentChange::Set {
      name:  OsString::from(VARIABLE),
      value: OsString::from(SECRET),
    });
  })
}

/// Parser for a named argument with a variable
fn secret_key() -> OptionParser<String> {
  long("key")
    .env(VARIABLE)
    .help("use this secret key\ntwo lines")
    .argument::<String>("KEY")
    .to_options()
}

#[test]
fn path_without_a_test_is_a_failure() -> Result<(), impl Debug> {
  ensure_that(
    with_variable("environment::no_such_child"),
    "child process runs nothing",
    |outcome| matches!(*outcome, Err(ChildFailure::NotRun(_))),
  )
  .map(drop)
}

#[test]
fn hidden_env() -> Result<(), impl Debug> {
  let visible = long("key").help("use this secret key\n two lines").argument::<String>("KEY");
  let hidden = env(VARIABLE).argument("KEY");
  let parser = construct!([visible, hidden]).to_options();

  stdout(
    &parser,
    &["-h"],
    "\
Usage: --key=KEY

Available options:
        --key=KEY  use this secret key
                   two lines
    -h, --help     Prints help information
",
  )?;

  stderr(&parser, &[], "environment variable `BPAF_SECRET_API_KEY` is not set")
}

#[test]
fn env_variable_is_not_set() -> Result<(), impl Debug> {
  stdout(
    &secret_key(),
    &["-h"],
    "\
Usage: --key=KEY

Available options:
        --key=KEY  use this secret key two lines
                   [env:BPAF_SECRET_API_KEY: N/A]
    -h, --help     Prints help information
",
  )
}

#[test]
fn env_variable() -> Result<(), ChildFailure> {
  with_variable("environment::env_variable_child")
}

#[test]
#[ignore = "needs a variable from env_variable"]
fn env_variable_child() -> Result<(), impl Debug> {
  let parser = secret_key();

  stdout(
    &parser,
    &["-h"],
    "\
Usage: --key=KEY

Available options:
        --key=KEY  use this secret key two lines
                   [env:BPAF_SECRET_API_KEY = \"top s3cr3t\"]
    -h, --help     Prints help information
",
  )?;

  parses(&parser, &["--key", "secret"], "secret".to_owned())?;
  parses(&parser, &[], SECRET.to_owned())
}

#[test]
fn many_env() -> Result<(), ChildFailure> {
  with_variable("environment::many_env_child")
}

#[test]
#[ignore = "needs a variable from many_env"]
fn many_env_child() -> Result<(), impl Debug> {
  let parser = short('v').env(VARIABLE).argument::<String>("USER").many().to_options();
  parses(&parser, &[], vec![SECRET.to_owned()])
}

#[test]
fn some_env() -> Result<(), ChildFailure> {
  with_variable("environment::some_env_child")
}

#[test]
#[ignore = "needs a variable from some_env"]
fn some_env_child() -> Result<(), impl Debug> {
  let parser = short('v').env(VARIABLE).argument::<String>("USER").some("a").to_options();
  parses(&parser, &[], vec![SECRET.to_owned()])
}

#[test]
fn env_hidden_arg() -> Result<(), ChildFailure> {
  with_variable("environment::env_hidden_arg_child")
}

#[test]
#[ignore = "needs a variable from env_hidden_arg"]
fn env_hidden_arg_child() -> Result<(), impl Debug> {
  parses(&env(VARIABLE).argument::<String>("USER").to_options(), &[], SECRET.to_owned())
}

#[test]
fn env_hidden_switch() -> Result<(), ChildFailure> {
  with_variable("environment::env_hidden_switch_child")
}

#[test]
#[ignore = "needs a variable from env_hidden_switch"]
fn env_hidden_switch_child() -> Result<(), impl Debug> {
  parses(&env(VARIABLE).switch().to_options(), &[], true)
}

#[test]
fn env_hidden_flag() -> Result<(), ChildFailure> {
  with_variable("environment::env_hidden_flag_child")
}

#[test]
#[ignore = "needs a variable from env_hidden_flag"]
fn env_hidden_flag_child() -> Result<(), impl Debug> {
  parses(&env(VARIABLE).flag(true, false).to_options(), &[], true)
}
