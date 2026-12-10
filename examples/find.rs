//! This is not a typical bpaf usage,
//! but you should be able to replicate command line used by find

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::io;
use std::io::Write as _;
use std::path::PathBuf;
use std::process::ExitCode;

use bpaf::OptionParser;
use bpaf::Parser as _;
use bpaf::any;
use bpaf::construct;
use bpaf::literal;
use bpaf::positional;

/// Things you can do with a file
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Access {
  /// `r`
  Read,
  /// `w`
  Write,
  /// `x`
  Exec,
}

/// Permissions to look for
#[derive(Debug, Clone)]
enum Perm {
  /// Files with all of those and maybe something else
  All(BTreeSet<Access>),
  /// Files with at least one of those
  Any(BTreeSet<Access>),
  /// Files with exactly those
  Exact(BTreeSet<Access>),
}

/// Files to look for
#[derive(Debug, Clone)]
struct Options {
  /// Look here
  paths: Vec<PathBuf>,
  /// Run this command for every file
  exec:  Option<Vec<OsString>>,
  /// File belongs to this user
  user:  Option<String>,
  /// File has those permissions
  perm:  Option<Perm>,
}

/// Parses any subset of `rwx`
fn parse_mode(input: &str) -> Result<BTreeSet<Access>, String> {
  input
    .chars()
    .map(|letter| match letter {
      'r' => Ok(Access::Read),
      'w' => Ok(Access::Write),
      'x' => Ok(Access::Exec),
      _ => Err(format!("{input} is not a valid permission string")),
    })
    .collect()
}

/// Parser for all the filters
#[allow(
  clippy::single_call_fn,
  reason = "documentation page about unusual parsers runs this one to show how it deals with `;`"
)]
fn options() -> OptionParser<Options> {
  // Parses -user xxx
  // match only literal "-user"
  let user_tag = literal("-user").anywhere();
  let user_name = positional::<String>("USER").help("User name");
  let user = construct!(user_tag, user_name).adjacent().map(|pair| pair.1).optional();

  // parsers -exec xxx yyy zzz ;
  let exec_tag = literal("-exec")
    .help("for every file find finds execute a separate shell command")
    .anywhere();
  let words = any::<OsString, _, _>("ITEM", |word| (word != ";").then_some(word))
    .help("command with its arguments, find will replace {} with a file name")
    .many();
  let end_tag = any::<String, _, _>(";", |word| (word == ";").then_some(()))
    .help("anything after literal \";\" will be considered a regular option again");
  let exec = construct!(exec_tag, words, end_tag)
    .adjacent()
    .map(|triple| triple.1)
    .optional();

  // parses symbolic permissions `-perm -mode`, `-perm /mode` and `-perm mode`
  let perm_tag = literal("-mode").anywhere();
  // `any` here is used to parse an arbitrary string that can also start with dash (-)
  // regular positional parser won't work here
  let mode = any::<String, _, _>("MODE", Some)
    .help("(perm | -perm | /perm), where perm is any subset of rwx characters, ex +rw")
    .parse(|text| match text.split_at_checked(1) {
      Some(("-", all)) => parse_mode(all).map(Perm::All),
      Some(("/", some)) => parse_mode(some).map(Perm::Any),
      _ => parse_mode(&text).map(Perm::Exact),
    });
  let perm = construct!(perm_tag, mode).adjacent().map(|pair| pair.1).optional();

  let paths = positional::<PathBuf>("PATH").many();

  construct!(Options {
    exec,
    user,
    perm,
    paths
  })
  .to_options()
}

fn main() -> ExitCode {
  options().run_with(|opts| -> io::Result<()> {
    let mut stdout = io::stdout().lock();
    for path in opts.paths {
      writeln!(stdout, "look in {}", path.display())?;
    }
    if let Some(name) = opts.user {
      writeln!(stdout, "for files of {name}")?;
    }
    match opts.perm {
      Some(Perm::All(access)) => writeln!(stdout, "with all of {} permissions", access.len())?,
      Some(Perm::Any(access)) => writeln!(stdout, "with any of {} permissions", access.len())?,
      Some(Perm::Exact(access)) => writeln!(stdout, "with exactly {} permissions", access.len())?,
      None => {}
    }
    if let Some(command) = opts.exec {
      writeln!(stdout, "and run a command with {} words", command.len())?;
    }
    Ok(())
  })
}
