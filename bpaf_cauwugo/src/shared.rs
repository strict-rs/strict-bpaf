//! Options used by several commands

use std::cell::Cell;
use std::ffi::OsString;
use std::process::Command;
use std::rc::Rc;

use bpaf::Bpaf;
use bpaf::Cx;
use bpaf::Parser;
use bpaf::construct;
use bpaf::long;
use bpaf::parsers::Named;
use bpaf::short;

use crate::CargoArgs;
use crate::metadata::Exec;
use crate::metadata::packages;
use crate::opts::parse_testable;
use crate::suggest::SuggestError;
use crate::suggest::Suggestions;
use crate::suggest::child_output;
use crate::suggest::suggest_available;

/// Switches to pass to cargo as is
pub type Flags = Vec<&'static str>;

/// Value of a parser that is already done, others use it for completion
pub type Remembered<T> = Rc<Cell<Option<T>>>;

/// A set of options somewhat shared between different cargo commands
///
/// Some are redundant :)
#[derive(Debug, Clone, Bpaf)]
#[bpaf(ignore_rustdoc)]
pub struct CargoOpts {
  /// Things to turn on or off
  #[bpaf(external)]
  pub flags: Flags,

  /// Number of parallel jobs, defaults to # of CPUs
  pub jobs: Option<usize>,

  #[bpaf(argument("TRIPLE"), complete(complete_available_target), optional)]
  /// Build for the target triple
  pub target: Option<String>,
}

impl CargoArgs for CargoOpts {
  fn pass_to(&self, args: &mut Vec<OsString>) {
    args.extend(self.flags.iter().map(OsString::from));
    pass_option(args, "--jobs", self.jobs.map(|jobs| jobs.to_string()));
    pass_option(args, "--target", self.target.as_ref());
  }
}

/// Add a named argument if there's a value for it
pub fn pass_option(args: &mut Vec<OsString>, name: &str, argument: Option<impl Into<OsString>>) {
  if let Some(present) = argument {
    args.extend([OsString::from(name), present.into()]);
  }
}

/// Optional short name, cargo option and a help message
pub type Switch = (Option<char>, &'static str, String);

/// Switches with optional short names that work the same way in cargo
pub fn parse_flags(known: impl IntoIterator<Item = Switch>) -> impl Parser<Flags> {
  let mut parser = bpaf::pure(Flags::new()).boxed();
  for (letter, flag, help) in known {
    let name = long(flag.trim_start_matches('-')).help(help.as_str());
    let named = letter.into_iter().fold(name, Cx::<Named>::short);
    let next = named.flag(Some(flag), None);
    parser = construct!(parser, next)
      .map(|(mut flags, enabled)| {
        flags.extend(enabled);
        flags
      })
      .boxed();
  }
  parser
}

/// Switches for [`CargoOpts`]
#[allow(
  clippy::single_call_fn,
  reason = "derive can only describe one field per option, all the switches end up in the same one"
)]
fn flags() -> impl Parser<Flags> {
  parse_flags([
    (Some('r'), "--release", "Use release mode with optimizations".to_owned()),
    (Some('q'), "--quiet", "Don't print cargo log messages".to_owned()),
    (None, "--frozen", "Require Cargo.lock and cache are up to date".to_owned()),
    (None, "--locked", "Require Cargo.lock is up to date".to_owned()),
    (None, "--offline", "Run without accessing the network".to_owned()),
    (None, "--no-default-features", "Do not activate the `default` feature".to_owned()),
    (None, "--all-features", "Activate all available features".to_owned()),
  ])
}

/// Switches for every target of some kind, `verb` goes to the help message
#[must_use]
pub fn parse_target_flags(verb: &str) -> impl Parser<Flags> + use<> {
  parse_flags([
    (None, "--lib", format!("{verb} the library")),
    (None, "--bins", format!("{verb} all the binaries")),
    (None, "--examples", format!("{verb} all examples")),
    (None, "--tests", format!("{verb} all tests")),
    (None, "--benches", format!("{verb} all benchmarks")),
  ])
}

/// Things to build
#[derive(Debug, Clone)]
pub struct PackageAndTestables {
  /// Package name
  pub package:   Option<&'static str>,
  /// Targets in this package or in all of them
  pub testables: Vec<Exec>,

  /// Package features
  pub features: Vec<String>,
}

impl CargoArgs for PackageAndTestables {
  fn pass_to(&self, args: &mut Vec<OsString>) {
    for testable in &self.testables {
      testable.pass_to(args);
    }
    if self.testables.is_empty() {
      pass_option(args, "--package", self.package);
    }
    for feature in &self.features {
      pass_option(args, "--features", Some(feature));
    }
  }
}

/// Stash successfully parsed value
pub fn remember<T, R, P>(parser: P, cell: &Remembered<R>) -> impl Parser<T> + use<T, R, P>
where
  P: Parser<T>,
  T: Copy + Into<Option<R>> + 'static,
  R: 'static,
{
  let shared = Rc::clone(cell);
  parser.map(move |parsed| {
    shared.set(parsed.into());
    parsed
  })
}

/// Name of a package from the workspace
#[must_use]
pub fn parse_package(help: &'static str) -> impl Parser<Option<&'static str>> {
  short('p')
    .long("package")
    .help(help)
    .argument::<String>("NAME")
    .complete(|input| match packages() {
      Ok(known) => suggest_available(&[input], known.iter().map(|pkg| pkg.name.as_str())),
      Err(error) => SuggestError::from(error).explain(),
    })
    .parse(|name| {
      let known = packages().map_err(ToString::to_string)?;
      let found = known.iter().find(|pkg| pkg.name == name);
      found
        .map(|pkg| pkg.name.as_str())
        .ok_or_else(|| format!("{name} is not a known package"))
    })
    .optional()
}

/// Features of the current package
#[allow(
  clippy::single_call_fn,
  reason = "features depend on the package from the same command line, the caller only connects them"
)]
#[must_use]
pub fn parse_features(cur_pkg: Remembered<&'static str>) -> impl Parser<Vec<String>> {
  short('F')
    .long("feature")
    .help("Feature to activate, one at a time")
    .argument::<String>("FEATURES")
    .many()
    .complete(move |input| {
      let current = cur_pkg
        .get()
        .and_then(|name| packages().ok()?.iter().find(|pkg| pkg.name == name));
      current.map_or_else(
        || vec![("<FEATURE>".to_owned(), None)],
        |pkg| suggest_available(input, pkg.features.keys().map(String::as_str)),
      )
    })
}

/// Package with its targets and features
#[must_use]
pub fn package_and_testables() -> impl Parser<PackageAndTestables> {
  let cur_pkg = Remembered::default();
  let testables = parse_testable(&cur_pkg).many();
  let features = parse_features(Rc::clone(&cur_pkg));
  let package = remember(parse_package("Package to check"), &cur_pkg);

  construct!(PackageAndTestables {
    package,
    testables,
    features
  })
}

/// Suggest targets installed with rustup
#[allow(
  clippy::single_call_fn,
  reason = "rustup knows about installed targets, the derived parser only needs a function name"
)]
fn complete_available_target(input: &String) -> Suggestions {
  match child_output(Command::new("rustup").args(["target", "list", "--installed"])) {
    Ok(installed) => suggest_available(&[input], installed.lines()),
    Err(error) => error.explain(),
  }
}
