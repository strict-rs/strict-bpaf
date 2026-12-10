//! `cargo test`

use std::ffi::OsString;
use std::process::Command;

use bpaf::Parser;
use bpaf::construct;
use bpaf::positional;

use crate::CargoArgs;
use crate::metadata::Exec;
use crate::metadata::ExecKind;
use crate::metadata::unique_target;
use crate::opts::complete_target_kind;
use crate::shared::CargoOpts;
use crate::shared::Flags;
use crate::shared::PackageAndTestables;
use crate::shared::Remembered;
use crate::shared::cargo_opts;
use crate::shared::package_and_testables;
use crate::shared::parse_target_flags;
use crate::shared::remember;
use crate::suggest::Suggestions;
use crate::suggest::child_output;

/// Run tests
#[derive(Debug, Clone)]
pub enum Test {
  /// Everything that matches
  All(Tests),
  /// One target or one test in it
  Specific(Specific),
}

impl CargoArgs for Test {
  fn pass_to(&self, args: &mut Vec<OsString>) {
    args.push(OsString::from("test"));
    match *self {
      Self::All(ref tests) => {
        tests.package_and_testables.pass_to(args);
        tests.cargo_opts.pass_to(args);
        args.extend(tests.targets.iter().map(OsString::from));
      }
      Self::Specific(ref specific) => {
        specific.target.pass_to(args);
        if let Some(ref name) = specific.name {
          args.extend(["--", "--exact", name].map(OsString::from));
        }
      }
    }
  }
}

/// Tests to run
#[derive(Debug, Clone)]
pub struct Tests {
  /// Shared options
  pub cargo_opts:            CargoOpts,
  /// Test every target of some kind
  pub targets:               Flags,
  /// Things to test
  pub package_and_testables: PackageAndTestables,
}

/// One target or one test in it
#[derive(Debug, Clone)]
pub struct Specific {
  /// Target with tests
  pub target: Exec,
  /// Test name
  pub name:   Option<String>,
}

/// Targets with tests
const TESTABLE: &[ExecKind] = &[ExecKind::Test, ExecKind::Lib, ExecKind::ProcMacro];

/// Ask the test harness for names of tests
#[allow(
  clippy::single_call_fn,
  reason = "names of tests come from a compiled program, unlike the rest of names that are in the metadata"
)]
fn complete_subtest_name(input: &str, current_test: Option<&Exec>) -> Suggestions {
  let Some(target) = current_test else {
    return Vec::new();
  };

  let mut args = ["test", "--quiet"].map(OsString::from).to_vec();
  target.pass_to(&mut args);
  args.extend(["--", "--list"].map(OsString::from));

  match child_output(Command::new("cargo").args(args)) {
    Ok(listed) => listed
      .lines()
      .filter_map(|line| line.strip_suffix(": test"))
      .filter(|name| name.starts_with(input))
      .map(|name| (name.to_owned(), None))
      .collect(),
    Err(error) => error.explain(),
  }
}

/// Parser for `cargo test`
#[must_use]
#[allow(
  clippy::single_call_fn,
  reason = "`cargo test` takes either the usual options or a name of a single test, one struct can not describe both"
)]
pub fn parse_test() -> impl Parser<Test> {
  let targets = parse_target_flags("Check");
  let general = construct!(Tests {
    cargo_opts(),
    targets,
    package_and_testables(),
  })
  .map(Test::All);

  let cur_exec = Remembered::default();
  let known_target = positional::<String>("TEST")
    .help("Test file name")
    .complete(|input| complete_target_kind(input, None, TESTABLE))
    .parse(|name| unique_target(None, &name, TESTABLE));
  let target = remember(known_target, &cur_exec);
  let name = positional::<String>("NAME")
    .help("Test name in a file")
    .complete(move |input| complete_subtest_name(input, cur_exec.get().as_ref()))
    .optional();
  let specific = construct!(Specific {
    target,
    name
  })
  .map(Test::Specific);

  construct!([general, specific])
    .to_options()
    .descr("Execute unit and integration tests")
    .command("test")
    .short('t')
}
