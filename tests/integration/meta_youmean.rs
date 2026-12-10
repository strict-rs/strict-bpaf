//! Suggestions for input with mistakes.

use std::fmt::Debug;

use bpaf::Bpaf;
use bpaf::Parser as _;
use bpaf::construct;
use bpaf::long;
use bpaf::positional;
use bpaf::pure;
use bpaf::short;

use super::parses;
use super::stderr;
use super::stdout;

#[test]
fn ambiguity() -> Result<(), impl Debug> {
  #[derive(Debug, Clone, Eq, PartialEq)]
  enum Parsed {
    Flags(Vec<bool>),
    Word(String),
  }

  let a0 = short('a').switch().many().map(Parsed::Flags);
  let a1 = short('a').argument::<String>("AAAAAA").map(Parsed::Word);
  let parser = construct!([a0, a1]).to_options();

  stderr(
    &parser,
    &["-aaaaaa"],
    "app supports `-a` as both an option and an option-argument, try to split `-aaaaaa` into individual\noptions (-a -a ..) or use \
     `-a=aaaaa` syntax to disambiguate",
  )?;

  // single char typos are too random
  stderr(&parser, &["-b"], "`-b` is not expected in this context")
}

#[test]
fn short_cmd() -> Result<(), impl Debug> {
  let parser = long("alpha").req_flag(()).to_options().command("beta").short('b').to_options();

  stderr(
    &parser,
    &["c"],
    "expected `COMMAND ...`, got `c`. Pass `--help` for usage information",
  )
}

/// Flags with long names only
#[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
enum Opts {
  /// `--llvm`
  Llvm,
  /// `--att`
  Att,
  /// Value for `fallback`
  #[bpaf(hide)]
  Dummy,
}

/// Error for `--llvm` with one dash
const ONE_DASH_LLVM: &str = "no such flag: `-llvm` (with one dash), did you mean `--llvm`?";

#[test]
fn double_dashes_no_fallback() -> Result<(), impl Debug> {
  stderr(&opts().to_options(), &["-llvm"], ONE_DASH_LLVM)
}

#[test]
fn double_dashes_fallback() -> Result<(), impl Debug> {
  stderr(&opts().fallback(Opts::Dummy).to_options(), &["-llvm"], ONE_DASH_LLVM)
}

#[test]
fn double_dash_with_optional_positional() -> Result<(), impl Debug> {
  let opts = opts().fallback(Opts::Dummy);
  let pos = positional::<String>("FILE").optional();
  let parser = construct!(opts, pos).to_options();

  stderr(&parser, &["make", "-llvm"], ONE_DASH_LLVM)
}

#[test]
fn inside_out_command_parser() -> Result<(), impl Debug> {
  #[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
  #[bpaf(options)]
  enum Cmd {
    #[bpaf(command)]
    Log {
      #[bpaf(long)]
      oneline: bool,
    },
  }

  parses(&cmd(), &["log", "--oneline"], Cmd::Log {
    oneline: true
  })?;

  // Can't parse "--oneline log" because oneline could be an argument instead of a flag
  // so log might not be a command, but we can try to make a better suggestion.
  stderr(
    &cmd(),
    &["--oneline", "log"],
    "flag `--oneline` is not valid in this context, did you mean to pass it to command `log`?",
  )
}

#[test]
fn flag_specified_twice() -> Result<(), impl Debug> {
  let parser = long("flag").switch().to_options();

  stderr(
    &parser,
    &["--flag", "--flag"],
    "argument `--flag` cannot be used multiple times in this context",
  )
}

#[test]
fn ux_discussion() -> Result<(), impl Debug> {
  #[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
  #[bpaf(adjacent)]
  struct ConfigSetBool {
    /// Set <key> to <bool>
    #[bpaf(long("setBool"))]
    set_bool: (),
    /// Configuration key
    #[bpaf(positional("key"))]
    key:      String,
    /// Configuration Value (bool)
    #[bpaf(positional("bool"))]
    value:    bool,
  }

  let aa = long("bool-flag").switch();
  let parser = construct!(config_set_bool(), aa).to_options();

  // everything before ":" comes from bpaf, after ":" - it's an error specific
  // to FromStr instance.
  stderr(
    &parser,
    &["--setBool", "key", "tru"],
    "couldn't parse `tru`: provided string was not `true` or `false`",
  )?;

  stderr(&parser, &["--bool-fla"], "no such flag: `--bool-fla`, did you mean `--bool-flag`?")?;

  stderr(
    &parser,
    &["--bool-flag", "--bool-flag"],
    "expected `--setBool`, got `--bool-flag`. Pass `--help` for usage information",
  )
}

#[test]
fn suggest_typo_fix() -> Result<(), impl Debug> {
  let parser = long("flag").switch().to_options();

  stderr(&parser, &["--fla"], "no such flag: `--fla`, did you mean `--flag`?")?;

  stderr(&parser, &["--fla", "--fla"], "no such flag: `--fla`, did you mean `--flag`?")
}

#[test]
fn better_error_message_with_typos() -> Result<(), impl Debug> {
  #[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
  #[bpaf(options)]
  enum Commands {
    /// Multi
    ///  Line
    ///  Comment
    #[bpaf(command)]
    Lines,

    #[bpaf(command)]
    Arguments(#[bpaf(external(arguments))] Arguments),
  }

  #[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
  struct Arguments {
    #[bpaf(short('e'), argument("Arg"))]
    env: Vec<String>,

    #[bpaf(positional("POS"))]
    args: Vec<String>,
  }

  let inner = arguments().map(Commands::Arguments).to_options();
  stderr(&inner, &["-a", "erg"], "`-a` is not expected in this context")?;

  stderr(&commands(), &["arguments", "-a", "erg"], "`-a` is not expected in this context")?;

  stdout(
    &inner,
    &["--help"],
    "\
Usage: [-e=<Arg>]... [POS]...

Available options:
    -e=<Arg>
    -h, --help  Prints help information
",
  )?;

  stdout(
    &commands(),
    &["--help"],
    "\
Usage: COMMAND ...

Available options:
    -h, --help  Prints help information

Available commands:
    lines       Multi
    arguments
",
  )
}

#[test]
fn big_conflict() -> Result<(), impl Debug> {
  let item_a = short('a').switch();
  let item_b = short('b').switch();
  let item_c = short('c').switch();
  let item_d = short('d').switch();
  let ab = construct!(item_a, item_b);
  let cd = construct!(item_c, item_d);
  let parser = construct!([ab, cd]).to_options();
  stderr(&parser, &["-a", "-b", "-c", "-d"], "`-c` cannot be used at the same time as `-a`")
}

#[test]
fn pure_conflict() -> Result<(), impl Debug> {
  let item_a = short('a').switch();
  let item_b = pure(false);
  let parser = construct!([item_a, item_b]).to_options();
  parses(&parser, &[], false)?;
  parses(&parser, &["-a"], true)
}
