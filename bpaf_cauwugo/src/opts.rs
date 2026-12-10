//! Top level options

use std::ffi::OsString;
use std::rc::Rc;

use bpaf::Bpaf;
use bpaf::Parser;
use bpaf::construct;
use bpaf::long;
use bpaf::positional;

use crate::CargoArgs;
use crate::add::Add;
use crate::add::parse_add;
use crate::clean::Clean;
use crate::clean::parse_clean;
use crate::compile::Compile;
use crate::compile::parse_build;
use crate::compile::parse_check;
use crate::metadata::Exec;
use crate::metadata::ExecKind;
use crate::metadata::targets;
use crate::metadata::unique_target;
use crate::run::Run;
use crate::run::parse_run;
use crate::shared::Remembered;
use crate::suggest::SuggestError;
use crate::suggest::Suggestions;
use crate::suggest::suggest_available;
use crate::test::Test;
use crate::test::parse_test;

#[derive(Debug, Clone, Bpaf)]
#[bpaf(ignore_rustdoc)]
/// Supported cargo commands
pub enum Cauwugo {
  /// `cargo add`
  Add(#[bpaf(external(parse_add))] Add),
  /// `cargo build`
  Build(#[bpaf(external(parse_build))] Compile),
  /// `cargo check`
  Check(#[bpaf(external(parse_check))] Compile),
  /// `cargo run`
  Run(#[bpaf(external(parse_run))] Run),
  /// `cargo clean`
  Clean(#[bpaf(external(parse_clean))] Clean),
  /// `cargo test`
  Test(#[bpaf(external(parse_test))] Test),
  // bench ?
}

impl CargoArgs for Cauwugo {
  fn pass_to(&self, args: &mut Vec<OsString>) {
    match *self {
      Self::Add(ref add) => add.pass_to(args),
      Self::Build(ref compile) | Self::Check(ref compile) => compile.pass_to(args),
      Self::Run(ref run) => run.pass_to(args),
      Self::Clean(ref clean) => clean.pass_to(args),
      Self::Test(ref tests) => tests.pass_to(args),
    }
  }
}

#[derive(Debug, Clone, Bpaf)]
#[bpaf(options, version)]
/// |      _~^~^~_
/// |  \) / >   < \ (/   run cargo commands with the power of dynamic completion
/// |    '_   w   _'
/// |   /  '-----' /
pub struct CauwugoOpts {
  /// Cauwugo will print underlying cargo command before proceeding
  pub bpaf_verbose: bool,

  /// Cauwugo won't perform actions, only show the intended command line
  pub bpaf_dry: bool,

  /// Command to pass to cargo
  #[bpaf(external)]
  pub cauwugo: Cauwugo,
}

/// Suggest names of targets, `None` stands for any package
#[must_use]
pub fn complete_target_kind(input: &str, package: Option<&'static str>, kinds: &'static [ExecKind]) -> Suggestions {
  match targets(package, kinds) {
    Ok(available) => suggest_available(&[input], available.map(|target| target.name)),
    Err(error) => SuggestError::from(error).explain(),
  }
}

/// Binary or example, with or without an option name
#[allow(
  clippy::single_call_fn,
  reason = "`cargo run` accepts a different set of targets than the rest of commands, both sets are defined here"
)]
pub fn parse_runnable(package: &Remembered<&'static str>) -> impl Parser<Exec> + use<> {
  const RUNNABLE: &[ExecKind] = &[ExecKind::Bin, ExecKind::Example];
  let completed_package = Rc::clone(package);
  let parsed_package = Rc::clone(package);
  let pos = positional::<String>("EXE")
    .complete(move |input| complete_target_kind(input, completed_package.get(), RUNNABLE))
    .parse(move |name| unique_target(parsed_package.get(), &name, RUNNABLE));
  let named = parse_named(package);
  construct!([pos, named])
}

/// Anything cargo can build separately
#[allow(
  clippy::single_call_fn,
  reason = "tests and benchmarks extend the list of named targets `cargo run` can handle"
)]
pub fn parse_testable(package: &Remembered<&'static str>) -> impl Parser<Exec> + use<> {
  let named = parse_named(package);
  let tests = parse_exec_target('t', "test", "use this test", &[ExecKind::Test], package);
  let bench = parse_exec_target('b', "bench", "use this benchmark", &[ExecKind::Bench], package);
  construct!([named, tests, bench])
}

/// Binary or example with an option name
fn parse_named(package: &Remembered<&'static str>) -> impl Parser<Exec> + use<> {
  let bin = parse_exec_target('b', "bin", "use this binary", &[ExecKind::Bin], package);
  let example = parse_exec_target('e', "example", "use this example", &[ExecKind::Example], package);
  construct!([bin, example])
}

/// Target with an option name
fn parse_exec_target(
  short_name: char,
  long_name: &'static str,
  help: &'static str,
  kinds: &'static [ExecKind],
  package: &Remembered<&'static str>,
) -> impl Parser<Exec> + use<> {
  let completed_package = Rc::clone(package);
  let parsed_package = Rc::clone(package);
  long(long_name)
    .short(short_name)
    .help(help)
    .argument::<String>("NAME")
    .complete(move |input| complete_target_kind(input, completed_package.get(), kinds))
    .parse(move |name| unique_target(parsed_package.get(), &name, kinds))
}

#[cfg(test)]
mod tests {
  use std::ffi::OsString;

  use bpaf::InvariantViolation;
  use strict_test_support::ComparisonFailure;
  use strict_test_support::ensure_eq;

  use super::cauwugo_opts;
  use crate::CargoArgs as _;

  /// Result of comparing arguments for cargo, `None` stands for a command line with mistakes.
  type ArgsCheck = Result<(), Box<ComparisonFailure<Option<Vec<OsString>>, Option<Vec<OsString>>>>>;

  /// Require this command line to turn into those arguments for cargo.
  fn passes<const N: usize>(command_line: &[&str], expected: Option<[&str; N]>) -> ArgsCheck {
    let outcome = cauwugo_opts().run_inner(command_line).ok();
    let args_for_cargo = outcome.map(|opts| {
      let mut args = Vec::new();
      opts.cauwugo.pass_to(&mut args);
      args
    });
    let wanted = expected.map(|words| words.map(OsString::from).to_vec());
    ensure_eq(args_for_cargo, wanted, "cargo gets the same request")
      .map(drop)
      .map_err(Box::new)
  }

  #[test]
  fn options_are_sane() -> Result<(), InvariantViolation> {
    cauwugo_opts().check_invariants()
  }

  #[test]
  fn build_and_check_share_options() -> ArgsCheck {
    passes(
      &["build", "-r", "--no-default-features", "--jobs", "2", "--lib"],
      Some(["build", "--release", "--no-default-features", "--jobs", "2", "--lib"]),
    )?;
    passes(
      &["check", "--target", "wasm32-wasip1", "--tests"],
      Some(["check", "--target", "wasm32-wasip1", "--tests"]),
    )
  }

  #[test]
  fn features_belong_to_a_package() -> ArgsCheck {
    passes(
      &["check", "-p", "bpaf_cauwugo", "-F", "one", "-F", "two"],
      Some(["check", "--package", "bpaf_cauwugo", "--features", "one", "--features", "two"]),
    )?;
    passes::<0>(&["check", "-p", "no such package"], None)
  }

  #[test]
  fn runnable_is_found_by_name() -> ArgsCheck {
    passes(
      &["run", "cauwugo", "--", "--help"],
      Some(["run", "--package", "bpaf_cauwugo", "--bin", "cauwugo", "--", "--help"]),
    )?;
    passes::<0>(&["run", "no such program"], None)
  }

  #[test]
  fn specific_test_has_an_exact_name() -> ArgsCheck {
    passes(
      &["test", "bpaf_cauwugo", "opts::tests::options_are_sane"],
      Some([
        "test",
        "--package",
        "bpaf_cauwugo",
        "--lib",
        "--",
        "--exact",
        "opts::tests::options_are_sane",
      ]),
    )?;
    passes(&["test", "--lib"], Some(["test", "--lib"]))
  }

  #[test]
  fn dependencies_come_from_several_sources() -> ArgsCheck {
    passes(&["add", "--dev", "bpaf"], Some(["add", "--dev", "bpaf"]))?;
    passes(
      &["add", "--git", "url", "--tag", "v1", "bpaf"],
      Some(["add", "--git", "url", "--tag", "v1", "bpaf"]),
    )?;
    passes(&["add", "--path", "../bpaf"], Some(["add", "--path", "../bpaf"]))
  }
}
