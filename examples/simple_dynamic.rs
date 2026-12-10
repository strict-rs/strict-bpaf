//! Simple dynamic completion example

use std::io;
use std::io::Write as _;
use std::process::ExitCode;

use bpaf::Bpaf;

/// Known crates with their descriptions
const CRATES: [(&str, &str); 9] = [
  ("cargo-hackerman", "Workspace hack management and package/feature query"),
  ("cargo-prebuilt", "Download prebuilt crate binaries"),
  ("cargo-show-asm", "Display generated assembly"),
  ("cargo-supply-chain", "Gather author, contributor, publisher data on crates"),
  ("chezmoi_modify_manager", "Chezmoi addon to patch ini files"),
  ("xvf", "Easy archive extraction"),
  ("newdoc", "Generate pre-populated module files"),
  ("nust64", "Tools for compiling a Rust project into an N64 ROM"),
  ("uggo", "CLI tool to query builds from u.gg"),
];

/// Suggest crates with names that start with the input
#[allow(
  clippy::single_call_fn,
  reason = "`complete` attribute needs a function, this is the dynamic part of the example"
)]
fn crates(input: &String) -> Vec<(&'static str, Option<&'static str>)> {
  CRATES
    .into_iter()
    .filter(|known| known.0.starts_with(input))
    .map(|known| (known.0, Some(known.1)))
    .collect()
}

#[derive(Debug, Clone, Copy, Bpaf)]
/// Format for generated report
#[bpaf(fallback(Format::Text))]
enum Format {
  /// Generate report in JSON format
  Json,
  /// Generate report in XML format
  Xml,
  /// Generate report in plaintext format
  Text,
}

#[derive(Debug, Clone, Bpaf)]
#[bpaf(options)]
/// Generate a report
struct Options {
  /// Select crate for analysis
  #[bpaf(long("crate"), argument("NAME"), complete(crates))]
  name:         String,
  /// Include dependencies into report
  dependencies: bool,
  /// Format for generated report
  #[bpaf(external)]
  format:       Format,
  /// Upload report to a url
  #[bpaf(positional("URL"))]
  upload:       Option<String>,
}

fn main() -> ExitCode {
  options().run_with(|opts| {
    let mut stdout = io::stdout().lock();
    match opts.format {
      Format::Json => write!(stdout, "json")?,
      Format::Xml => write!(stdout, "xml")?,
      Format::Text => write!(stdout, "plaintext")?,
    }
    write!(stdout, " report about {}", opts.name)?;
    if opts.dependencies {
      write!(stdout, " and its dependencies")?;
    }
    if let Some(url) = opts.upload {
      write!(stdout, " goes to {url}")?;
    }
    writeln!(stdout)
  })
}
