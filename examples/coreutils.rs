//! This example implements parsers for a few coreutils tools - they tend to have complicated CLI
//! rules due to historical reasons

use std::io;
use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

use bpaf::Bpaf;
use bpaf::Parser;
use bpaf::construct;

/// You can extend parsers with your own methods
trait ExtraParsers<T> {
  /// Assuming parser can consume one of several values - try to consume them all and return
  /// last one
  fn my_last(self) -> Box<dyn Parser<T>>;
}

impl<T, P> ExtraParsers<T> for P
where
  P: Parser<T> + 'static,
  T: 'static,
{
  fn my_last(self) -> Box<dyn Parser<T>> {
    let message = "need to specify at least once";
    self.some(message).parse(move |mut parsed| parsed.pop().ok_or(message)).boxed()
  }
}

#[derive(Debug, Clone, Copy, Bpaf)]
#[bpaf(ignore_rustdoc)]
/// What to say about a checksum
enum Verbosity {
  /// Display warnings
  #[bpaf(short, long)]
  Warn,
  /// Display only diagnostics
  #[bpaf(short, long)]
  Quiet,
  /// Display status only
  #[bpaf(short, long)]
  Status,
}

/// The last one wins
#[allow(
  clippy::single_call_fn,
  reason = "checksum commands of coreutils share verbosity options, this example has only one of them"
)]
fn parse_verbosity() -> impl Parser<Verbosity> {
  verbosity().my_last().fallback(Verbosity::Status)
}

#[derive(Debug, Clone, Copy, Bpaf)]
#[bpaf(ignore_rustdoc)]
/// How to read a file
enum Mode {
  /// Use binary mode
  #[bpaf(short, long)]
  Binary,
  /// Use text mode
  #[bpaf(short, long)]
  Text,
}

/// The last one wins here too
#[allow(
  clippy::single_call_fn,
  reason = "text and binary modes override each other, a derived parser alone rejects the second one"
)]
fn parse_mode() -> impl Parser<Mode> {
  mode().last().fallback(Mode::Text).debug_fallback()
}

#[derive(Debug, Clone, Copy, Bpaf)]
#[bpaf(command)]
/// Print machine architecture.
struct Arch;

#[derive(Debug, Clone, Bpaf)]
#[bpaf(command("b2sum"))]
/// Print or check BLAKE2 (512-bit) checksums.
struct B2Sum {
  /// How to read files
  #[bpaf(external(parse_mode))]
  mode: Mode,

  /// What to do with files
  #[bpaf(external)]
  sums: Sums,

  /// What to say about a checksum
  #[bpaf(external(parse_verbosity))]
  check_output: Verbosity,

  /// exit non-zero for improperly formatted checksum lines
  strict: bool,

  #[bpaf(positional("FILE"), ignore_rustdoc)]
  /// Files to use
  files: Vec<PathBuf>,
}

#[derive(Debug, Clone, Copy, Bpaf)]
#[bpaf(ignore_rustdoc)]
/// Read or write checksums
struct Sums {
  /// read BLAKE2 sums from the FILEs and check them
  #[bpaf(short, long)]
  check: bool,

  /// create a BSD-style checksum
  tag: bool,
}

#[derive(Debug, Clone, Bpaf)]
#[bpaf(command)]
/// Base32 encode or decode FILE, or standard input, to standard output.
struct Base32 {
  /// decode data
  #[bpaf(long, short)]
  decode:         bool,
  #[bpaf(long, short)]
  /// when decoding, ignore non-alphabet characters
  ignore_garbage: bool,

  #[bpaf(
    long,
    short,
    argument("COLS"),
    optional,
    map(|cols: Option<usize>| cols.filter(|width| *width > 0)),
    fallback(Some(76)),
    debug_fallback
  )]
  /// wrap encoded lines after COLS character
  ///  Use 0 to disable line wrapping
  wrap: Option<usize>,

  #[bpaf(positional("FILE"))]
  /// With no FILE, or when FILE is -, read standard input.
  file: Option<PathBuf>,
}

#[derive(Debug, Clone, Bpaf)]
#[bpaf(command, ignore_rustdoc)]
/// Strip directory and suffix from names
struct Basename {
  /// support multiple arguments and treat each as a NAME
  #[bpaf(short('a'), long)]
  multiple: bool,

  /// remove a trailing SUFFIX; implies -a
  #[bpaf(short, long, argument("SUFFIX"), optional)]
  suffix: Option<String>,

  ///  end each output line with NUL, not newline
  #[bpaf(short, long)]
  zero: bool,

  /// Print NAME with any leading directory components removed.
  #[bpaf(positional("NAME"), many)]
  names: Vec<String>,
}

/// One option can imply another
#[allow(
  clippy::single_call_fn,
  reason = "`--suffix` implies `--multiple`, so the derived parser needs an extra step"
)]
fn parse_basename() -> impl Parser<Basename> {
  basename().map(|mut opts| {
    opts.multiple |= opts.suffix.is_some();
    opts
  })
}

#[derive(Debug, Clone, Copy, Bpaf)]
#[bpaf(ignore_rustdoc)]
/// Shortcuts for several options
struct Extra {
  #[bpaf(short('A'), long)]
  /// equivalent to -vET
  show_all: bool,

  /// equivalent to -vE
  #[bpaf(short('e'))]
  show_non_printing_ends: bool,
}

#[derive(Debug, Clone, Copy, Bpaf)]
#[bpaf(fallback(NumberingMode::None), ignore_rustdoc)]
/// Lines to number
enum NumberingMode {
  #[bpaf(hide)]
  /// Don't number lines, default behavior
  None,

  /// Number nonempty output lines, overrides -n
  #[bpaf(short('b'), long("number-nonblank"))]
  NonEmpty,

  /// Number all output lines
  #[bpaf(short('n'), long("number"))]
  All,
}

#[derive(Debug, Clone, Copy, Bpaf)]
#[bpaf(ignore_rustdoc)]
/// Whitespace to make visible
struct Whitespace {
  #[bpaf(short('T'), long)]
  /// display TAB characters as ^I
  show_tabs: bool,

  /// display $ at end of each line
  #[bpaf(short('E'))]
  show_ends: bool,
}

#[derive(Debug, Clone, Bpaf)]
#[bpaf(ignore_rustdoc)]
/// Concatenate files
struct Cat {
  /// Whitespace to make visible
  #[bpaf(external)]
  whitespace: Whitespace,

  /// use ^ and M- notation, except for LFD and TAB
  #[bpaf(short('v'), long)]
  show_nonprinting: bool,

  /// Lines to number
  #[bpaf(external(numbering_mode))]
  number: NumberingMode,

  #[bpaf(short('s'), long)]
  /// suppress repeated empty output lines
  squeeze_blank: bool,

  #[bpaf(positional("FILE"), many)]
  /// Concatenate FILE(s) to standard output.
  files: Vec<PathBuf>,
}

/// Replace shortcuts with what they stand for
#[allow(
  clippy::single_call_fn,
  reason = "shortcuts of `cat` are parsed separately and then merged with the options they stand for"
)]
fn parse_cat() -> impl Parser<Cat> {
  construct!(extra(), cat())
    .map(|(shortcuts, mut opts)| {
      opts.whitespace.show_tabs |= shortcuts.show_all;
      opts.whitespace.show_ends |= shortcuts.show_all || shortcuts.show_non_printing_ends;
      opts.show_nonprinting |= shortcuts.show_all || shortcuts.show_non_printing_ends;
      opts
    })
    .to_options()
    .command("cat")
}

#[derive(Debug, Clone, Bpaf)]
#[bpaf(options)]
/// Several programs in one
enum Options {
  /// `arch`
  Arch(#[bpaf(external(arch))] Arch),
  /// `b2sum`
  B2Sum(#[bpaf(external(b2_sum))] B2Sum),
  /// `base32`
  Base32(#[bpaf(external(base32))] Base32),
  /// `basename`
  Basename(#[bpaf(external(parse_basename))] Basename),
  /// `cat`
  Cat(#[bpaf(external(parse_cat))] Cat),
}

impl B2Sum {
  /// Describe what it would do
  fn show(&self, stdout: &mut impl Write) -> io::Result<()> {
    match self.mode {
      Mode::Binary => writeln!(stdout, "b2sum of binary files")?,
      Mode::Text => writeln!(stdout, "b2sum of text files")?,
    }
    match self.check_output {
      Verbosity::Warn => writeln!(stdout, "with warnings")?,
      Verbosity::Quiet => writeln!(stdout, "with diagnostics only")?,
      Verbosity::Status => writeln!(stdout, "with status only")?,
    }
    writeln!(
      stdout,
      "check: {}, tag: {}, strict: {}",
      self.sums.check, self.sums.tag, self.strict
    )?;
    writeln!(stdout, "files: {}", self.files.len())?;
    Ok(())
  }
}

impl Base32 {
  /// Describe the conversion
  fn show(&self, stdout: &mut impl Write) -> io::Result<()> {
    writeln!(stdout, "base32, decode: {}, ignore garbage: {}", self.decode, self.ignore_garbage)?;
    if let Some(cols) = self.wrap {
      writeln!(stdout, "wrap after {cols} characters")?;
    }
    if let Some(ref path) = self.file {
      writeln!(stdout, "file: {}", path.display())?;
    }
    Ok(())
  }
}

impl Cat {
  /// Describe the output
  fn show(&self, stdout: &mut impl Write) -> io::Result<()> {
    match self.number {
      NumberingMode::None => writeln!(stdout, "cat")?,
      NumberingMode::NonEmpty => writeln!(stdout, "cat, number nonempty lines")?,
      NumberingMode::All => writeln!(stdout, "cat, number all lines")?,
    }
    writeln!(stdout, "tabs: {}, ends: {}", self.whitespace.show_tabs, self.whitespace.show_ends)?;
    writeln!(stdout, "nonprinting: {}, squeeze: {}", self.show_nonprinting, self.squeeze_blank)?;
    writeln!(stdout, "files: {}", self.files.len())?;
    Ok(())
  }
}

fn main() -> ExitCode {
  options().run_with(|program| {
    let mut stdout = io::stdout().lock();
    match program {
      Options::Arch(Arch) => writeln!(stdout, "arch"),
      Options::B2Sum(opts) => opts.show(&mut stdout),
      Options::Base32(opts) => opts.show(&mut stdout),
      Options::Basename(opts) => {
        writeln!(stdout, "basename, multiple: {}, zero: {}", opts.multiple, opts.zero)?;
        writeln!(stdout, "suffix: {}", opts.suffix.unwrap_or_default())?;
        writeln!(stdout, "names: {}", opts.names.join(" "))
      }
      Options::Cat(opts) => opts.show(&mut stdout),
    }
  })
}
