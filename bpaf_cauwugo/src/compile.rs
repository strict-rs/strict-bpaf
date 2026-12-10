//! `cargo build` and `cargo check`

use std::ffi::OsString;

use bpaf::Parser;
use bpaf::construct;

use crate::CargoArgs;
use crate::shared::CargoOpts;
use crate::shared::Flags;
use crate::shared::PackageAndTestables;
use crate::shared::cargo_opts;
use crate::shared::package_and_testables;
use crate::shared::parse_target_flags;

/// Compile something without running it
#[derive(Debug, Clone)]
pub struct Compile {
  /// Cargo command to use
  pub command:               &'static str,
  /// Shared options
  pub cargo_opts:            CargoOpts,
  /// Things to compile
  pub package_and_testables: PackageAndTestables,
  /// Compile every target of some kind
  pub targets:               Flags,
}

impl CargoArgs for Compile {
  fn pass_to(&self, args: &mut Vec<OsString>) {
    args.push(OsString::from(self.command));
    self.package_and_testables.pass_to(args);
    self.cargo_opts.pass_to(args);
    args.extend(self.targets.iter().map(OsString::from));
  }
}

/// Parser for `cargo build`
#[must_use]
#[allow(clippy::single_call_fn, reason = "top level enum refers to this parser by name")]
pub fn parse_build() -> impl Parser<Compile> {
  let descr = "Compile a local package or parts of it and all of its dependencies";
  parse_compile("build", 'b', "Build", descr)
}

/// Parser for `cargo check`
#[must_use]
#[allow(
  clippy::single_call_fn,
  reason = "`cargo check` differs from `cargo build` only in names, they are gathered here"
)]
pub fn parse_check() -> impl Parser<Compile> {
  let descr = "Check a local package or parts of it and all of its dependencies for errors";
  parse_compile("check", 'c', "Check", descr)
}

/// Both commands take the same options
fn parse_compile(name: &'static str, alias: char, verb: &'static str, descr: &'static str) -> impl Parser<Compile> {
  let command = bpaf::pure(name);
  let targets = parse_target_flags(verb);
  construct!(Compile {
    command,
    cargo_opts(),
    package_and_testables(),
    targets,
  })
  .to_options()
  .descr(descr)
  .command(name)
  .short(alias)
}
