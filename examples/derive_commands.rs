//! Snippet from cargo-hackerman crate, shows how to use derive to parse commands and
//! conditional skip for options
//!
//! Command explain takes 3 parameters: required crate name and optional feature and crate version,
//! user is allowed to omit either field. This example uses simplified `is_version`, in practice you
//! would would use semver crate.
//!
//! End user would be able to run commands like
//!
//! ```console
//! $ cargo hackerman explain random 314
//! > random, version 314
//! $ cargo hackerman explain serde derive
//! > serde, feature derive
//! ```

use std::io;
use std::io::Write as _;
use std::process::ExitCode;

use bpaf::Bpaf;
use bpaf::Parser;
use bpaf::positional;

#[derive(Debug, Clone, Bpaf)]
#[bpaf(options("hackerman"))]
/// Hack management
enum Action {
  #[bpaf(command("explain"))]
  /// Explain why a crate is in the dependency tree
  Explain {
    #[bpaf(positional("CRATE"))]
    /// Crate name
    krate:   String,
    #[bpaf(external(feature_if))]
    /// Feature name
    feature: Option<String>,
    #[bpaf(external(version_if))]
    /// Crate version
    version: Option<String>,
  },
}

/// Feature name, if there's one
#[allow(
  clippy::single_call_fn,
  reason = "`external` refers to a parser by the name of a function, this one skips versions"
)]
fn feature_if() -> impl Parser<Option<String>> {
  // here feature starts as any string on a command line that does not start with a dash
  positional::<String>("FEATURE")
    // guard restricts it such that it can't be a valid version
    .guard(|text| !is_version(text), "")
    // last two steps describe what to do with strings in this position but are actually
    // versions.
    // optional allows parser to represent an ignored value with None
    .optional()
    // and catch lets optional to handle parse failures coming from guard
    .catch()
}

/// Crate version, if there's one
#[allow(
  clippy::single_call_fn,
  reason = "derived parser calls this function for the last field of the command"
)]
fn version_if() -> impl Parser<Option<String>> {
  positional::<String>("VERSION")
    .guard(|text| is_version(text), "")
    .optional()
    .catch()
}

/// Only digits?
fn is_version(text: &str) -> bool {
  text.chars().all(char::is_numeric)
}

fn main() -> ExitCode {
  action().fallback_to_usage().run_with(|parsed| {
    let Action::Explain {
      krate,
      feature,
      version,
    } = parsed;
    let mut stdout = io::stdout().lock();
    write!(stdout, "{krate}")?;
    if let Some(name) = feature {
      write!(stdout, ", feature {name}")?;
    }
    if let Some(number) = version {
      write!(stdout, ", version {number}")?;
    }
    writeln!(stdout)
  })
}
