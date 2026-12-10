//! Primitive items.

use std::ffi::OsString;
use std::fmt::Debug;
use std::str::FromStr as _;

use bpaf::Bpaf;
use bpaf::OptionParser;
use bpaf::Parser as _;
use bpaf::any;
use bpaf::positional;
use bpaf::short;

use super::after_switch;
use super::parses;
use super::stderr;

#[test]
fn get_any_simple() -> Result<(), impl Debug> {
  let parser: OptionParser<(bool, OsString)> = after_switch('a', any("REST", Some).help("any help"));

  parses(&parser, &["-a", "-b"], (true, OsString::from("-b")))?;
  parses(&parser, &["-b", "-a"], (true, OsString::from("-b")))?;
  parses(&parser, &["-b=foo", "-a"], (true, OsString::from("-b=foo")))
}

#[test]
fn get_any_many() -> Result<(), impl Debug> {
  let parser: OptionParser<(bool, Vec<OsString>)> = after_switch('a', any("REST", Some).help("any help").many());

  parses(&parser, &["-a", "-b"], (true, vec![OsString::from("-b")]))?;
  parses(&parser, &["-b", "-a"], (true, vec![OsString::from("-b")]))?;
  parses(
    &parser,
    &["-b", "-a", "-b"],
    (true, vec![OsString::from("-b"), OsString::from("-b")]),
  )
}

#[test]
fn get_any_many2() -> Result<(), impl Debug> {
  let parser: OptionParser<Vec<OsString>> = any("REST", Some).many().to_options();

  parses(&parser, &["-vvv"], vec![OsString::from("-vvv")])
}

#[test]
fn get_any_magic() -> Result<(), impl Debug> {
  let parser = short('b')
    .argument::<String>("anana")
    .adjacent()
    .guard(|body| body == "anana", "not anana")
    .optional()
    .catch()
    .map(|body| body.is_some())
    .to_options();

  // -b anana - isn't a -banana
  stderr(&parser, &["-b", "anana"], "`-b` is not expected in this context")?;

  // close enough :)
  parses(&parser, &["-b=anana"], true)?;

  parses(&parser, &["-banana"], true)?;
  parses(&parser, &[], false)
}

#[test]
fn from_str_works_with_parse() -> Result<(), impl Debug> {
  let parser = positional::<String>("A").parse(|text| usize::from_str(&text)).to_options();

  parses(&parser, &["42"], 42)
}

#[test]
fn squashed_short_names() -> Result<(), impl Debug> {
  let parser = after_switch('a', short('b').argument::<String>("B"));

  // "-ab=foo" is not supported, instead "-Obits=2048" is parsed as "-O" with "bits=2048" body
  // https://github.com/pacak/bpaf/issues/121

  // an odd one, short flag a is squashed with short argument b
  parses(&parser, &["-ab", "foo"], (true, "foo".to_owned()))?;

  // same, but body for b is adjacent as well
  parses(&parser, &["-abfoo"], (true, "foo".to_owned()))?;

  // normal
  parses(&parser, &["-a", "-bfoo"], (true, "foo".to_owned()))
}

#[test]
fn command_alias() -> Result<(), impl Debug> {
  #[derive(Debug, Bpaf, Clone, Eq, PartialEq)]
  #[bpaf(options)]
  enum Groups {
    #[bpaf(command("top"), long("top-alias"))]
    Command,
  }

  parses(&groups(), &["top"], Groups::Command)?;
  parses(&groups(), &["top-alias"], Groups::Command)
}
