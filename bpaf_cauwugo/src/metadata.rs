//! Information about the workspace

use std::ffi::OsString;
use std::sync::LazyLock;

use cargo_metadata::CargoOpt;
use cargo_metadata::Metadata;
use cargo_metadata::MetadataCommand;
use cargo_metadata::Package;
use cargo_metadata::Target;
use cargo_metadata::TargetKind;

use crate::CargoArgs;

/// Cargo can't describe the workspace
pub type MetadataError = &'static cargo_metadata::Error;

/// Workspace in the current directory
static METADATA: LazyLock<Result<Metadata, cargo_metadata::Error>> = LazyLock::new(|| {
  MetadataCommand::new()
    .manifest_path("./Cargo.toml")
    .features(CargoOpt::AllFeatures)
    .no_deps()
    .exec()
});

/// Packages of the workspace
///
/// # Errors
///
/// Fails if there's no workspace in the current directory or it is broken
pub fn packages() -> Result<&'static [Package], MetadataError> {
  METADATA.as_ref().map(|metadata| metadata.packages.as_slice())
}

/// Can programs from this package complete their own arguments?
///
/// Controlled by `bpaf` in `workspace.metadata.cauwugo`, either for all the packages at once or
/// with a list of names
#[must_use]
#[allow(
  clippy::single_call_fn,
  reason = "configuration comes from the same metadata as the targets and is tested separately from them"
)]
pub fn bpaf_passthough_for(pkg: &str) -> bool {
  let enabled = METADATA
    .as_ref()
    .ok()
    .and_then(|metadata| metadata.workspace_metadata.get("cauwugo")?.get("bpaf"));
  enabled.is_some_and(|setting| {
    let listed = || {
      setting
        .as_array()
        .is_some_and(|names| names.iter().any(|name| name.as_str() == Some(pkg)))
    };
    setting.as_bool().unwrap_or_else(listed)
  })
}

/// Kind of a target cargo can run, test or build separately
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExecKind {
  /// Binary
  Bin,
  /// Example
  Example,
  /// Integration test
  Test,
  /// Benchmark
  Bench,
  /// Library
  Lib,
  /// Procedural macro
  ProcMacro,
}

impl ExecKind {
  /// Get a kind of cargo target, if it's one of the supported ones
  #[must_use]
  pub fn of(target: &Target) -> Option<Self> {
    let supported = [
      (TargetKind::Bin, Self::Bin),
      (TargetKind::Example, Self::Example),
      (TargetKind::Test, Self::Test),
      (TargetKind::Bench, Self::Bench),
      (TargetKind::Lib, Self::Lib),
      (TargetKind::ProcMacro, Self::ProcMacro),
    ];
    let kind = target.kind.first()?;
    supported.into_iter().find_map(|(known, exec)| (known == *kind).then_some(exec))
  }
}

/// Target cargo can run, test or build separately
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Exec {
  /// Package name
  pub pkg:  &'static str,
  /// Target name
  pub name: &'static str,
  /// Target kind
  pub kind: ExecKind,
}

impl Exec {
  /// Is it the same target, possibly in any package?
  #[must_use]
  pub fn matches(self, package: Option<&str>, target: &Target) -> bool {
    self.name == target.name && package.is_none_or(|pkg| pkg == self.pkg) && ExecKind::of(target) == Some(self.kind)
  }
}

impl CargoArgs for Exec {
  fn pass_to(&self, args: &mut Vec<OsString>) {
    let selector = match self.kind {
      ExecKind::Bin => "--bin",
      ExecKind::Example => "--example",
      ExecKind::Test => "--test",
      ExecKind::Bench => "--bench",
      ExecKind::Lib | ExecKind::ProcMacro => "--lib",
    };
    args.extend(["--package", self.pkg, selector].map(OsString::from));
    // package can have only one library
    if selector != "--lib" {
      args.push(OsString::from(self.name));
    }
  }
}

/// all the targets of those kinds, `None` stands for any package
///
/// # Errors
///
/// Fails if information about the workspace is not available
pub fn targets(package: Option<&'static str>, kinds: &'static [ExecKind]) -> Result<impl Iterator<Item = Exec>, MetadataError> {
  let selected = packages()?
    .iter()
    .filter(move |pkg| package.is_none_or(|name| pkg.name == name));
  Ok(selected.flat_map(move |pkg| {
    pkg.targets.iter().filter_map(move |target| {
      let kind = ExecKind::of(target).filter(|kind| kinds.contains(kind))?;
      Some(Exec {
        pkg: &pkg.name,
        name: &target.name,
        kind,
      })
    })
  }))
}

/// The only target with this name, `None` stands for any package
///
/// # Errors
///
/// Explains why the name is not good enough
pub fn unique_target(package: Option<&'static str>, name: &str, kinds: &'static [ExecKind]) -> Result<Exec, String> {
  let mut found = targets(package, kinds)
    .map_err(ToString::to_string)?
    .filter(|target| target.name == name);
  match (found.next(), found.next()) {
    (None, _) => Err(format!("{name} is not a known name")),
    (Some(_), Some(_)) => Err(format!("{name} is not a unique name")),
    (Some(exec), None) => Ok(exec),
  }
}

#[cfg(test)]
mod tests {
  use std::ffi::OsString;

  use strict_test_support::ComparisonFailure;
  use strict_test_support::ensure_eq;

  use super::Exec;
  use super::ExecKind;
  use super::bpaf_passthough_for;
  use super::unique_target;
  use crate::CargoArgs as _;

  /// Result of comparing two values of the same type.
  type Compared<T> = Result<(), Box<ComparisonFailure<T, T>>>;

  /// This very crate.
  const PKG: &str = "bpaf_cauwugo";

  /// Binary of this crate.
  const CAUWUGO: Exec = Exec {
    pkg:  PKG,
    name: "cauwugo",
    kind: ExecKind::Bin,
  };

  #[test]
  fn targets_are_found_by_name() -> Compared<[Result<Exec, String>; 3]> {
    let found = [
      unique_target(None, "cauwugo", &[ExecKind::Bin]),
      unique_target(None, "cauwugo", &[ExecKind::Test]),
      unique_target(Some("no such package"), "cauwugo", &[ExecKind::Bin]),
    ];
    let unknown = || Err("cauwugo is not a known name".to_owned());
    ensure_eq(found, [Ok(CAUWUGO), unknown(), unknown()], "kind and package limit the search")
      .map(drop)
      .map_err(Box::new)
  }

  #[test]
  fn targets_turn_into_arguments() -> Compared<Vec<OsString>> {
    let mut args = Vec::new();
    CAUWUGO.pass_to(&mut args);
    let library = Exec {
      kind: ExecKind::Lib,
      ..CAUWUGO
    };
    library.pass_to(&mut args);
    let expected = ["--package", PKG, "--bin", "cauwugo", "--package", PKG, "--lib"];
    ensure_eq(args, expected.map(OsString::from).to_vec(), "only a library goes without a name")
      .map(drop)
      .map_err(Box::new)
  }

  #[test]
  fn passthrough_is_configured_for_the_whole_workspace() -> Compared<bool> {
    // tests run in the directory of a package, cargo finds the workspace from there
    ensure_eq(bpaf_passthough_for(PKG), true, "workspace enables it")
      .map(drop)
      .map_err(Box::new)
  }
}
