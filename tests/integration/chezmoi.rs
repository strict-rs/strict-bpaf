//! Completion and parsing in a program with many alternatives.

use std::fmt::Debug;
use std::path::PathBuf;
use std::str::FromStr;

use bpaf::Bpaf;
use bpaf::Parser;
use bpaf::ShellComp;
use bpaf::short;

use super::completes;
use super::parses;

/// Place to look for a program
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
enum Style {
  /// Program is in PATH
  InPath,
  /// Program is in .utils of chezmoi source state
  InSrc,
}

impl FromStr for Style {
  type Err = &'static str;

  fn from_str(text: &str) -> Result<Self, Self::Err> {
    match text {
      "path" => Ok(Self::InPath),
      "src" => Ok(Self::InSrc),
      _ => Err("Not valid"),
    }
  }
}

/// Parser for `--style`
fn style() -> impl Parser<Style> {
  const DEFAULT: Style = Style::InPath;
  let styles = [("path", Some("Is path")), ("src", Some("Is src"))];

  short('t')
    .long("style")
    .help("help message for style")
    .argument::<String>("STYLE")
    .complete(move |input| styles.into_iter().filter(|style| style.0.starts_with(input)).collect())
    .parse(|x| x.parse())
    .fallback(DEFAULT)
}

/// Actions of a program
#[derive(Debug, Eq, PartialEq, Bpaf)]
#[bpaf(options, version)]
enum Options {
  /// Process a single file (containing settings).
  Process(#[bpaf(positional("FILE"), complete_shell(&ShellComp::File{mask: None}))] PathBuf),
  Add {
    /// Add a file
    #[bpaf(short('a'), long("add"))]
    _a:    (),
    #[bpaf(external)]
    style: Style,
    #[bpaf(positional("FILE"), complete_shell(&ShellComp::File{mask: None}))]
    files: Vec<PathBuf>,
  },
  Smart {
    /// Smartly add a file
    #[bpaf(short('s'), long("smart-add"))]
    _a:    (),
    #[bpaf(external)]
    style: Style,
    #[bpaf(positional("FILE"), complete_shell(&ShellComp::File{mask: None}))]
    files: Vec<PathBuf>,
  },
  Doctor {
    /// Perform environment sanity check
    #[bpaf(long("doctor"))]
    _a: (),
  },
  Update {
    /// Perform self update
    #[bpaf(short('u'), long("upgrade"))]
    _a:         (),
    /// Do not ask for confirmation before applying updates
    #[bpaf(long("no-confirm"))]
    no_confirm: bool,
  },
}

#[test]
fn completion_test_1() -> Result<(), impl Debug> {
  let parser = options();

  let everything = "\
--add\t--add\t\tAdd a file
--style\t--style=STYLE\t\thelp message for style
--smart-add\t--smart-add\t\tSmartly add a file
--style\t--style=STYLE\t\thelp message for style
--doctor\t--doctor\t\tPerform environment sanity check
--upgrade\t--upgrade\t\tPerform self update
--no-confirm\t--no-confirm\t\tDo not ask for confirmation before applying updates

File { mask: None }
File { mask: None }
File { mask: None }
";
  completes(&parser, &[""], everything)?;
  completes(&parser, &["--"], everything)?;

  // style is valid in two different branches, as far as bpaf is concerned they might be
  // different. Hopefully shell can deduplicate it?
  completes(
    &parser,
    &["--s"],
    "\
--style\t--style=STYLE\t\thelp message for style
--smart-add\t--smart-add\t\tSmartly add a file
--style\t--style=STYLE\t\thelp message for style

",
  )?;

  completes(
    &parser,
    &["--smart-add", ""],
    "\
--style\t--style=STYLE\t\thelp message for style

File { mask: None }
",
  )
}

#[test]
fn completion_test_2() -> Result<(), impl Debug> {
  #[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
  #[bpaf(options, version)]
  enum Options {
    /// Process a single file (containing settings).
    Process(#[bpaf(positional("FILE"), complete_shell(&ShellComp::File{mask: None}))] PathBuf),

    /// Perform environment sanity check
    #[bpaf(long("doctor"))]
    Doctor,
  }

  let parser = options();

  completes(
    &parser,
    &["-"],
    "\
--doctor\t--doctor\t\tPerform environment sanity check

File { mask: None }
",
  )?;

  parses(&parser, &["chezmoi.toml"], Options::Process(PathBuf::from("chezmoi.toml")))
}

#[test]
fn completion_test_3() -> Result<(), impl Debug> {
  #[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
  #[bpaf(options, version)]
  enum Options {
    /// Process a single file (containing settings).
    Process(#[bpaf(positional("FILE"), complete_shell(&ShellComp::File{mask: None}))] PathBuf),

    /// Perform environment sanity check
    #[bpaf(long("doctor"))]
    Doctor,

    /// Print docs
    #[bpaf(long("document"))]
    Doc,
  }

  let parser = options();

  completes(
    &parser,
    &["--"],
    "\
--doctor\t--doctor\t\tPerform environment sanity check
--document\t--document\t\tPrint docs

File { mask: None }
",
  )?;

  parses(&parser, &["chezmoi.toml"], Options::Process(PathBuf::from("chezmoi.toml")))
}

#[test]
fn completion_test_4() -> Result<(), impl Debug> {
  #[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
  #[bpaf(options, version)]
  enum Options {
    /// Process a single file (containing settings).
    Process(#[bpaf(positional("FILE"), complete_shell(&ShellComp::File{mask: None}))] PathBuf),

    /// Perform environment sanity check
    #[bpaf(long("doctor"))]
    Doctor,

    /// Print docs
    #[bpaf(long("document"))]
    Doc,
  }

  let parser = options();

  completes(
    &parser,
    &["--d"],
    "\
--doctor\t--doctor\t\tPerform environment sanity check
--document\t--document\t\tPrint docs

",
  )?;

  parses(&parser, &["chezmoi.toml"], Options::Process(PathBuf::from("chezmoi.toml")))
}
