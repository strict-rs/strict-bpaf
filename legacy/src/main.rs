//! Smoke test for the minimum supported Rust version, uses both derive and combinatoric API

use std::io;
use std::io::Write as _;
use std::path::PathBuf;
use std::process::ExitCode;

use bpaf::Bpaf;
use bpaf::Parser;
use bpaf::ShellComp;
use bpaf::construct;
use bpaf::long;
use bpaf::positional;

#[derive(Debug, Clone, Bpaf)]
#[bpaf(options, version)]
/// Check that bpaf works
struct Options {
  /// Use more features
  #[bpaf(short, long, fallback(1), display_fallback)]
  level:  u32,
  /// Output format
  #[bpaf(external, fallback(Format::Text))]
  format: Format,
  /// Where to look
  #[bpaf(external(parse_source))]
  source: Source,
}

#[derive(Debug, Clone, Copy, Bpaf)]
/// Output format
enum Format {
  /// Make it readable
  Text,
  /// Print the documentation
  Markdown,
}

/// Where to look
#[derive(Debug, Clone)]
struct Source {
  /// Search there for names
  root:  PathBuf,
  /// Names to look for
  names: Vec<String>,
}

/// Dynamic completion, adjacency and repetition in one parser
#[allow(
  clippy::single_call_fn,
  reason = "a derived parser that calls a combinatoric one is a part of the smoke test"
)]
fn parse_source() -> impl Parser<Source> {
  let root = long("root")
    .help("Search in this directory")
    .argument::<PathBuf>("DIR")
    .complete_shell(&ShellComp::Dir {
      mask: None
    })
    .fallback(PathBuf::from("."));
  let names = positional::<String>("NAME")
    .help("Name to look for")
    .complete(|input| {
      ["alpha", "beta"]
        .into_iter()
        .filter(|name| name.starts_with(input))
        .map(|name| (name, None))
        .collect()
    })
    .many();
  construct!(Source {
    root,
    names
  })
}

fn main() -> ExitCode {
  options().run_with(|opts| match opts.format {
    Format::Text => writeln!(
      io::stdout(),
      "level {}: {} in {}",
      opts.level,
      opts.source.names.join(", "),
      opts.source.root.display()
    ),
    Format::Markdown => write!(io::stdout(), "{}", options().render_markdown("legacy")),
  })
}
