//! Builds the workspace examples that pages run as programs.
//!
//! A page directory `tests/pages/<name>/` that has an example `../examples/<name>.rs` of the same
//! name shows that example and runs it. The examples are built in release, so this build does not
//! wait for the lock that the build running this script holds, and the renderer finds them in
//! `DOCS2_EXAMPLES`.

use std::env;
use std::ffi::OsStr;
use std::fs;
use std::io;
use std::io::Write as _;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;
use std::process::ExitStatus;

use thiserror::Error;

/// Why the examples could not be built.
#[derive(Debug, Error)]
enum BuildError {
  /// Cargo did not set a variable that it sets for every build script.
  #[error("cargo did not set {0}")]
  Variable(&'static str),
  /// The page directories could not be listed, or Cargo could not be started.
  #[error(transparent)]
  Io(#[from] io::Error),
  /// The examples are built in a directory that a build directive can't name.
  #[error("{} is not valid UTF-8", .0.display())]
  Directory(PathBuf),
  /// The examples failed to build.
  #[error("building the examples failed with {0}")]
  Examples(ExitStatus),
}

fn main() -> Result<(), BuildError> {
  let mut directives = io::stdout().lock();
  for input in ["tests/pages", "../examples", "../src", "../bpaf_derive/src", "build.rs"] {
    writeln!(directives, "cargo::rerun-if-changed={input}")?;
  }

  let mut examples = Vec::new();
  for entry in fs::read_dir("tests/pages")? {
    let page = entry?;
    let name = page.file_name();
    if page.file_type()?.is_dir() && Path::new("../examples").join(&name).with_extension("rs").is_file() {
      examples.push(name);
    }
  }

  let package = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").ok_or(BuildError::Variable("CARGO_MANIFEST_DIR"))?);
  let target = env::var_os("CARGO_TARGET_DIR").map_or_else(|| package.join("../target"), PathBuf::from);
  let status = Command::new(env::var_os("CARGO").ok_or(BuildError::Variable("CARGO"))?)
    .args(["build", "--release", "--package=bpaf", "--target-dir"])
    .arg(&target)
    .args(examples.iter().flat_map(|name| [OsStr::new("--example"), name]))
    .status()?;
  if !status.success() {
    return Err(BuildError::Examples(status));
  }

  let built = target.join("release/examples");
  let directory = built.to_str().ok_or_else(|| BuildError::Directory(built.clone()))?;
  writeln!(directives, "cargo::rustc-env=DOCS2_EXAMPLES={directory}")?;
  Ok(())
}
