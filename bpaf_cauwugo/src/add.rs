//! `cargo add`

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::Command;

use bpaf::Bpaf;
use bpaf::Parser;

use crate::CargoArgs;
use crate::shared::parse_package;
use crate::shared::pass_option;
use crate::suggest::Suggestions;
use crate::suggest::child_output;

#[derive(Debug, Clone, Bpaf)]
#[bpaf(command, generate(parse_add))]
/// Add dependencies to a Cargo.toml manifest file
pub struct Add {
  /// Package to change
  #[bpaf(external)]
  pub package: Option<&'static str>,

  /// Kind of a dependency
  #[bpaf(external)]
  pub dest: Dest,

  /// Don't actually write the manifest
  pub dry_run: bool,

  /// Place to get the dependency from
  #[bpaf(external)]
  pub source: Source,
}

#[derive(Debug, Clone, Copy, Bpaf)]
#[bpaf(fallback(Dest::Normal), ignore_rustdoc)]
/// Kind of a dependency
pub enum Dest {
  /// Add as dev dependency
  Dev,

  /// Add as build dependency
  Build,

  #[bpaf(hide)]
  /// Add as a regular dependency
  Normal,
}

#[derive(Debug, Clone, Bpaf)]
#[bpaf(ignore_rustdoc)]
/// Place to get the dependency from
pub enum Source {
  /// Git repository
  Git {
    #[bpaf(long, argument("URI"))]
    /// Git repository location
    git: String,

    #[bpaf(long, argument("BRANCH"))]
    /// Git branch to download the crate from
    branch: Option<String>,

    #[bpaf(long, argument("TAG"))]
    /// Git tag to download the crate from
    tag: Option<String>,

    #[bpaf(long, argument("REV"))]
    /// Git reference to download the crate from
    rev: Option<String>,

    /// Package name
    #[bpaf(positional("DEP"))]
    // we can go to the URL and check what the names are available there...
    name: Option<String>,
  },
  /// Local directory
  Local {
    /// Filesystem path to local crate to add
    path: PathBuf,

    /// Package name
    #[bpaf(positional("DEP"))]
    // and ask cargo for names available there...
    name: Option<String>,
  },
  /// Package registry
  Crates {
    /// Package registry to use instead of crates.io
    registry: Option<String>,

    /// Package name
    #[bpaf(positional("DEP"), complete(complete_available_package))]
    name: String,
  },
}

/// ask cargo search for all the available packages matching the name
///
/// There's no filtering - squatted names and such are suggested too
#[allow(
  clippy::single_call_fn,
  reason = "crates.io is the only source of names that are not available locally"
)]
fn complete_available_package(name: &String) -> Suggestions {
  if name.is_empty() {
    return vec![("<PACKAGE>".to_owned(), None)];
  }
  // greedy cargo will print only 100 or so at most :(
  let found = match child_output(Command::new("cargo").args(["search", "--limit", "100", name])) {
    Ok(found) => found,
    Err(error) => return error.explain(),
  };
  found
    .lines()
    .filter(|line| line.starts_with(name))
    .filter_map(|line| {
      let (full_package, descr) = line.split_once(" # ")?;
      let package = full_package.split(' ').next()?;
      Some((package.to_owned(), Some(descr.to_owned())))
    })
    .collect()
}

impl CargoArgs for Add {
  fn pass_to(&self, args: &mut Vec<OsString>) {
    args.push(OsString::from("add"));
    pass_option(args, "--package", self.package);
    match self.dest {
      Dest::Dev => args.push(OsString::from("--dev")),
      Dest::Build => args.push(OsString::from("--build")),
      Dest::Normal => {}
    }
    if self.dry_run {
      args.push(OsString::from("--dry-run"));
    }
    match self.source {
      Source::Git {
        ref git,
        ref branch,
        ref tag,
        ref rev,
        ref name,
      } => {
        pass_option(args, "--git", Some(git));
        pass_option(args, "--branch", branch.as_ref());
        pass_option(args, "--tag", tag.as_ref());
        pass_option(args, "--rev", rev.as_ref());
        args.extend(name.iter().map(OsString::from));
      }
      Source::Local {
        ref path,
        ref name,
      } => {
        pass_option(args, "--path", Some(path));
        args.extend(name.iter().map(OsString::from));
      }
      Source::Crates {
        ref registry,
        ref name,
      } => {
        args.push(OsString::from(name));
        pass_option(args, "--registry", registry.as_ref());
      }
    }
  }
}

/// Package to change
#[allow(
  clippy::single_call_fn,
  reason = "`external` can not pass a help message, so `add` has its own version of this parser"
)]
fn package() -> impl Parser<Option<&'static str>> {
  parse_package("Package to add a new dependency to")
}
