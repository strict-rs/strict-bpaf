<details><summary><tt>examples/derive_show_asm.rs</tt></summary>

```no_run
//! Parsing snippet from cargo-show-asm
//! Derive + typed fallback + external both with and without name

use std::convert::Infallible;
use std::env;
use std::io;
use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

use bpaf::Bpaf;
use bpaf::Parser;
use bpaf::ShellComp;
use bpaf::construct;
use bpaf::long;

#[derive(Clone, Debug, Bpaf)]
#[bpaf(options("asm"))] // derives cargo helper for cargo-asm
/// Show generated code
struct Options {
  /// Path to Cargo.toml
  #[bpaf(external(parse_manifest_path))]
  manifest_path:     PathBuf,
  /// Custom target directory for generated artifacts
  #[bpaf(argument("DIR"))]
  target_dir:        Option<PathBuf>,
  /// Package to use if ambigous
  #[bpaf(long, short, argument("SPEC"))]
  package:           Option<String>,
  /// Artifact to use
  #[bpaf(external, optional)]
  focus:             Option<Focus>,
  /// What to build
  #[bpaf(external)]
  plan:              Plan,
  /// Where to get dependencies from
  #[bpaf(external)]
  access:            Access,
  /// How to render output
  #[bpaf(external)]
  format:            Format,
  /// Output type
  #[bpaf(external, fallback(Syntax::Intel))]
  syntax:            Syntax,
  /// Item to pick from the output
  #[bpaf(external)]
  selected_function: SelectedFunction,
}

#[derive(Debug, Clone, Copy, Bpaf)]
#[bpaf(ignore_rustdoc)]
/// Options for the build itself
struct Plan {
  /// Produce a build plan instead of actually building
  dry:    bool,
  /// Requires Cargo.lock and cache are up to date
  frozen: bool,
}

#[derive(Debug, Clone, Copy, Bpaf)]
#[bpaf(ignore_rustdoc)]
/// Options for dependencies
struct Access {
  /// Requires Cargo.lock is up to date
  locked:  bool,
  /// Run without accessing the network
  offline: bool,
}

#[derive(Debug, Clone, Bpaf)]
/// Item to pick from the output
struct SelectedFunction {
  /// Complete or partial function name to filter
  #[bpaf(positional("FUNCTION"))]
  function: Option<String>,
  /// Select nth item from a filtered list
  #[bpaf(positional("INDEX"), fallback(0))]
  nth:      usize,
}

/// Full path to the manifest
#[allow(
  clippy::single_call_fn,
  reason = "default path depends on the current directory, which an attribute can not express"
)]
fn parse_manifest_path() -> impl Parser<PathBuf> {
  long("manifest-path")
    .help("Path to Cargo.toml")
    .argument::<PathBuf>("PATH")
    .complete_shell(&ShellComp::File {
      mask: Some("*.toml")
    })
    .parse(|path| {
      // cargo-metadata wants to see
      if path.is_absolute() {
        Ok(path)
      } else {
        env::current_dir()?.join(path).canonicalize()
      }
    })
    .fallback_with(|| env::current_dir().map(|dir| dir.join("Cargo.toml")))
}

#[derive(Debug, Clone, Copy, Bpaf)]
/// How to render output
struct Format {
  /// Print interleaved Rust code
  rust: bool,

  /// Color highlighting
  #[bpaf(external(color_detection))]
  color: Color,

  /// include full demangled name instead of just prefix
  full_name: bool,
}

/// Color highlighting
#[derive(Debug, Clone, Copy)]
enum Color {
  /// Enabled
  On,
  /// Disabled
  Off,
}

#[derive(Debug, Clone, Copy, Bpaf)]
/// Pick output type
///
/// included help
///
///
/// Extended help
enum Syntax {
  /// Generate assembly using Intel style
  Intel,
  /// Generate assembly using AT&T style
  Att,
}

/// Ask the terminal unless there's an explicit choice
#[allow(
  clippy::single_call_fn,
  reason = "two flags and a detected default produce a single value"
)]
fn color_detection() -> impl Parser<Color> {
  let yes = long("color").help("Enable color highlighting").req_flag(Color::On);
  let no = long("no-color").help("Disable color highlighting").req_flag(Color::Off);
  construct!([yes, no]).fallback_with::<_, Infallible>(|| {
    // we can call for supports-color crate here
    Ok(Color::On)
  })
}

/// Suggest examples with names that start with the input
#[allow(
  clippy::single_call_fn,
  reason = "a real program gets this list from cargo, so it stays separate from the parser"
)]
fn comp_examples(prefix: &String) -> Vec<(&'static str, Option<&'static str>)> {
  // in the actual app we can ask cargo-metadata for this info
  ["derive_show_asm", "coreutils", "comonad"]
    .into_iter()
    .filter(|name| name.starts_with(prefix))
    .map(|name| (name, None))
    .collect()
}

#[derive(Debug, Clone, Bpaf)]
/// Select artifact to use for analysis
///
/// Only one is valid
enum Focus {
  /// Show results from library code
  Lib,

  /// Test with this name
  Test(
    /// Show results from a test
    #[bpaf(long("test"), argument("TEST"))]
    String,
  ),

  /// Benchmark with this name
  Bench(
    /// Show results from a benchmark
    #[bpaf(long("bench"), argument("BENCH"))]
    String,
  ),

  /// Example with this name
  Example(
    /// Show results from an example
    #[bpaf(long("example"), argument("EXAMPLE"), complete(comp_examples))]
    String,
  ),

  /// Binary with this name
  Bin(
    /// Show results from a binary
    #[bpaf(long("bin"), argument("BIN"))]
    String,
  ),
}

impl Focus {
  /// Print the selected artifact
  fn show(&self, stdout: &mut impl Write) -> io::Result<()> {
    match *self {
      Self::Lib => writeln!(stdout, "library"),
      Self::Test(ref name) => writeln!(stdout, "test: {name}"),
      Self::Bench(ref name) => writeln!(stdout, "benchmark: {name}"),
      Self::Example(ref name) => writeln!(stdout, "example: {name}"),
      Self::Bin(ref name) => writeln!(stdout, "binary: {name}"),
    }
  }
}

impl Format {
  /// Print rendering options
  fn show(self, stdout: &mut impl Write) -> io::Result<()> {
    writeln!(stdout, "rust: {}, full name: {}", self.rust, self.full_name)?;
    match self.color {
      Color::On => writeln!(stdout, "with colors"),
      Color::Off => writeln!(stdout, "without colors"),
    }
  }
}

fn main() -> ExitCode {
  options().run_with(|opts| -> io::Result<()> {
    let mut stdout = io::stdout().lock();
    writeln!(stdout, "manifest: {}", opts.manifest_path.display())?;
    if let Some(dir) = opts.target_dir {
      writeln!(stdout, "target directory: {}", dir.display())?;
    }
    if let Some(name) = opts.package {
      writeln!(stdout, "package: {name}")?;
    }
    if let Some(focus) = opts.focus {
      focus.show(&mut stdout)?;
    }
    writeln!(stdout, "dry: {}, frozen: {}", opts.plan.dry, opts.plan.frozen)?;
    writeln!(stdout, "locked: {}, offline: {}", opts.access.locked, opts.access.offline)?;
    opts.format.show(&mut stdout)?;
    match opts.syntax {
      Syntax::Intel => writeln!(stdout, "Intel syntax")?,
      Syntax::Att => writeln!(stdout, "AT&T syntax")?,
    }
    if let Some(name) = opts.selected_function.function {
      writeln!(stdout, "function: {name}, index {}", opts.selected_function.nth)?;
    }
    Ok(())
  })
}

```

</details>

<details><summary>Output</summary>

Example defines this parser


<pre>
$ derive_show_asm --help
Show generated code

Usage: derive_show_asm [--manifest-path=PATH] [--target-dir=DIR] [-p=SPEC] [--lib | --test=TEST |
--bench=BENCH | --example=EXAMPLE | --bin=BIN] [--dry] [--frozen] [--locked] [--offline] [--rust] [
--color | --no-color] [--full-name] [--intel | --att] [FUNCTION] [INDEX]

Select artifact to use for analysis
   Only one is valid
        --lib                 Show results from library code
        --test=TEST           Show results from a test
        --bench=BENCH         Show results from a benchmark
        --example=EXAMPLE     Show results from an example
        --bin=BIN             Show results from a binary

How to render output
        --rust                Print interleaved Rust code
        --color               Enable color highlighting
        --no-color            Disable color highlighting
        --full-name           include full demangled name instead of just prefix

Pick output type
   included help
        --intel               Generate assembly using Intel style
        --att                 Generate assembly using AT&amp;T style

Item to pick from the output
    FUNCTION                  Complete or partial function name to filter
    INDEX                     Select nth item from a filtered list

Available options:
        --manifest-path=PATH  Path to Cargo.toml
        --target-dir=DIR      Custom target directory for generated artifacts
    -p, --package=SPEC        Package to use if ambigous
        --dry                 Produce a build plan instead of actually building
        --frozen              Requires Cargo.lock and cache are up to date
        --locked              Requires Cargo.lock is up to date
        --offline             Run without accessing the network
    -h, --help                Prints help information
</pre>


By default completion system lists all possible cases


<pre>
% derive_show_asm \t
% derive_show_asm
--manifest-path=PATH     -- Path to Cargo.toml
--target-dir=DIR         -- Custom target directory for generated artifacts
--package=SPEC           -- Package to use if ambigous
--dry                    -- Produce a build plan instead of actually building
--frozen                 -- Requires Cargo.lock and cache are up to date
--locked                 -- Requires Cargo.lock is up to date
--offline                -- Run without accessing the network
Select artifact to use for analysis
--lib                    -- Show results from library code
--test=TEST              -- Show results from a test
--bench=BENCH            -- Show results from a benchmark
--example=EXAMPLE        -- Show results from an example
--bin=BIN                -- Show results from a binary
How to render output
--rust                   -- Print interleaved Rust code
--color                  -- Enable color highlighting
--no-color               -- Disable color highlighting
--full-name              -- include full demangled name instead of just prefix
Pick output type
--intel                  -- Generate assembly using Intel style
--att                    -- Generate assembly using AT&T style
Item to pick from the output
FUNCTION: Complete or partial function name to filter
</pre>


But when user tries to complete example name - it only lists examples produced by
`comp_examples` function


<pre>
% derive_show_asm --example \t
% derive_show_asm --example
Select artifact to use for analysis
EXAMPLE: Show results from an example
derive_show_asm
coreutils
comonad
</pre>


And completes the full name when user gives enough information


<pre>
% derive_show_asm --example cor\t
% derive_show_asm --example coreutils
</pre>

</details>