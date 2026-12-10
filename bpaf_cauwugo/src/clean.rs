//! `cargo clean`

use std::ffi::OsString;

use bpaf::Bpaf;
use bpaf::Parser;

use crate::CargoArgs;
use crate::shared::CargoOpts;
use crate::shared::cargo_opts;
use crate::shared::parse_package;
use crate::shared::pass_option;

#[derive(Debug, Clone, Bpaf)]
#[bpaf(command, generate(parse_clean))]
/// Remove artifacts that cargo has generated in the past
pub struct Clean {
  /// Shared options
  #[bpaf(external)]
  pub cargo_opts: CargoOpts,

  /// Package to clean
  #[bpaf(external)]
  pub package: Option<&'static str>,
}

impl CargoArgs for Clean {
  fn pass_to(&self, args: &mut Vec<OsString>) {
    args.push(OsString::from("clean"));
    pass_option(args, "--package", self.package);
    self.cargo_opts.pass_to(args);
  }
}

/// Package to clean
#[allow(
  clippy::single_call_fn,
  reason = "cleaning a package needs a different explanation than changing it"
)]
fn package() -> impl Parser<Option<&'static str>> {
  parse_package("Package to clean artifacts for")
}
