//! Layout of help messages.

use std::fmt;
use std::fmt::Debug;
use std::fmt::Display;

use bpaf::Bpaf;
use bpaf::Doc;
use bpaf::OptionParser;
use bpaf::Parser;
use bpaf::construct;
use bpaf::long;
use bpaf::positional;
use bpaf::pure;
use bpaf::short;
use strict_test_support::ensure_eq;

use super::Checked;
use super::Message;
use super::parses;
use super::stderr;
use super::stdout;

#[test]
fn help_after_switch() -> Result<(), impl Debug> {
  let parser = short('a').switch().help("this is help").to_options();
  stdout(
    &parser,
    &["--help"],
    "Usage: [-a]\n\nAvailable options:\n    -a          this is help\n    -h, --help  Prints help information\n",
  )
}

#[test]
fn fallback_to_usage() -> Result<(), impl Debug> {
  let item_a = short('a').argument::<usize>("A").to_options().fallback_to_usage();

  stdout(
    &item_a,
    &[],
    "Usage: -a=A\n\nAvailable options:\n    -a=A\n    -h, --help  Prints help information\n",
  )
}

#[test]
fn fallback_to_usage_nested() -> Result<(), impl Debug> {
  let item_a = short('a')
    .argument::<usize>("A")
    .to_options()
    .fallback_to_usage()
    .command("cmd")
    .to_options();

  stdout(
    &item_a,
    &["cmd"],
    "Usage: cmd -a=A\n\nAvailable options:\n    -a=A\n    -h, --help  Prints help information\n",
  )
}

#[test]
fn fancy_meta() -> Result<(), impl Debug> {
  let item_a = long("trailing-comma").argument::<String>("all|es5|none");
  let item_b = long("stdin-file-path").argument::<String>("PATH");
  let parser = construct!(item_a, item_b).to_options();

  stdout(
    &parser,
    &["--help"],
    "\
Usage: --trailing-comma=<all|es5|none> --stdin-file-path=PATH

Available options:
        --trailing-comma=<all|es5|none>
        --stdin-file-path=PATH
    -h, --help  Prints help information
",
  )
}

#[test]
fn decorations() -> Result<(), impl Debug> {
  let parser = short('p')
    .long("parser")
    .env("BPAF_VARIABLE")
    .argument::<String>("ARG")
    .to_options()
    .descr("descr\n descr")
    .header("header\n header")
    .footer("footer\n footer")
    .version("version")
    .usage("custom usage");

  stdout(
    &parser,
    &["--help"],
    "\
descr
descr

custom usage

header
header

Available options:
    -p, --parser=ARG  [env: BPAF_VARIABLE]
    -h, --help        Prints help information
    -V, --version     Prints version information

footer
footer
",
  )
}

#[test]
fn very_long_switch() -> Result<(), impl Debug> {
  let item_a = short('p')
    .long("ppppppppppppppppppppppppppppppppppppp")
    .help("this is help for megapotato")
    .argument::<usize>("MEGAPOTATO");
  let item_b = short('b').long("batman").help("help for batman").switch();
  let parser = construct!(item_a, item_b).to_options();

  stdout(
    &parser,
    &["--help"],
    "\
Usage: -p=MEGAPOTATO [-b]

Available options:
    -p, --ppppppppppppppppppppppppppppppppppppp=MEGAPOTATO  this is help for megapotato
    -b, --batman  help for batman
    -h, --help    Prints help information
",
  )
}

/// Parser for `-a C | -b C`, where `item` makes each `C` from its help, `first` and `second`
fn either_branch_with<T, P>(item: impl Fn(&'static str) -> P, first: &'static str, second: &'static str) -> OptionParser<((), T)>
where
  P: Parser<T> + 'static,
  T: 'static,
{
  let item_a = short('a').req_flag(());
  let item_b = short('b').req_flag(());
  let c1 = item(first);
  let c2 = item(second);
  let ac = construct!(item_a, c1);
  let bc = construct!(item_b, c2);
  construct!([ac, bc]).to_options()
}

#[test]
fn duplicate_items_same_help() -> Result<(), impl Debug> {
  let parser = either_branch_with(|help| short('c').help(help).switch(), "c", "c");

  stdout(
    &parser,
    &["--help"],
    "\
Usage: (-a [-c] | -b [-c])

Available options:
    -a
    -c          c
    -b
    -h, --help  Prints help information
",
  )
}

#[test]
fn duplicate_items_dif_help() -> Result<(), impl Debug> {
  let parser = either_branch_with(|help| short('c').help(help).switch(), "c1", "c2");

  stdout(
    &parser,
    &["--help"],
    "\
Usage: (-a [-c] | -b [-c])

Available options:
    -a
    -c          c1
    -b
    -c          c2
    -h, --help  Prints help information
",
  )
}

#[test]
fn duplicate_pos_items_same_help() -> Result<(), impl Debug> {
  let parser = either_branch_with(|help| positional::<String>("C").help(help), "C", "C");

  stdout(
    &parser,
    &["--help"],
    "\
Usage: (-a C | -b C)

Available positional items:
    C           C

Available options:
    -a
    -b
    -h, --help  Prints help information
",
  )
}

#[test]
fn duplicate_pos_items_diff_help() -> Result<(), impl Debug> {
  let parser = either_branch_with(|help| positional::<String>("C").help(help), "C1", "C2");

  stdout(
    &parser,
    &["--help"],
    "\
Usage: (-a C | -b C)

Available positional items:
    C           C1
    C           C2

Available options:
    -a
    -b
    -h, --help  Prints help information
",
  )
}

#[test]
fn enum_with_docs() -> Result<(), impl Debug> {
  #[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
  /// Pick mode:
  enum Mode {
    /// help
    ///
    /// absent
    Intel,

    /// help
    ///
    /// Hidden
    Att,
  }

  stdout(
    &mode().to_options(),
    &["--help"],
    "\
Usage: (--intel | --att)

Pick mode:
        --intel  help
        --att    help

Available options:
    -h, --help   Prints help information
",
  )
}

#[test]
fn anywhere_invariant_check() -> Result<(), impl Debug> {
  #[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
  #[bpaf(adjacent)]
  struct Fooo {
    tag:  (),
    #[bpaf(positional("NAME"))]
    /// help for name
    name: String,
    #[bpaf(positional("VAL"))]
    /// help for val
    val:  String,
  }

  let item_a = short('a').help("help for a").switch();
  let item_b = short('b').help("help for b").switch();
  let parser = construct!(item_a, fooo(), item_b).to_options();

  let expected = "\
Usage: [-a] --tag NAME VAL [-b]

Available options:
    -a          help for a
  --tag NAME VAL
    NAME        help for name
    VAL         help for val

    -b          help for b
    -h, --help  Prints help information
";

  let observed = (parser.run_inner(&["--help"]).map_err(Message::from), parser.check_invariants());
  ensure_eq(observed, (Err(Message::Stdout(expected.to_owned())), Ok(())), "parser is valid")
    .map(drop)
    .map_err(Box::new)
}

#[test]
fn multi_arg_help() -> Result<(), impl Debug> {
  let item_a = short('f').long("flag").help("flag help").req_flag(());
  let item_b = short('e').long("extra").help("extra strange").switch();
  let item_c = positional::<String>("NAME").help("pos1 help");
  let item_d = positional::<bool>("STATE").help("pos2 help");
  let combo = construct!(item_a, item_b, item_c, item_d).adjacent().optional();
  let verbose = short('v').long("verbose").help("verbose").switch();
  let detailed = long("detailed").short('d').help("detailed").switch();
  let parser = construct!(verbose, combo, detailed).to_options();

  stdout(
    &parser,
    &["--help"],
    "\
Usage: [-v] [-f [-e] NAME STATE] [-d]

Available options:
    -v, --verbose   verbose
  -f [-e] NAME STATE
    -f, --flag      flag help
    -e, --extra     extra strange
    NAME            pos1 help
    STATE           pos2 help

    -d, --detailed  detailed
    -h, --help      Prints help information
",
  )
}

#[test]
fn multi_pos_help() -> Result<(), impl Debug> {
  let item_a = positional::<String>("NAME").help("name help");
  let item_b = positional::<String>("VAL").help("val help");
  let combo = construct!(item_a, item_b).adjacent();
  let verbose = short('v').long("verbose").switch();
  let parser = construct!(verbose, combo).to_options();
  stdout(
    &parser,
    &["--help"],
    "\
Usage: [-v] NAME VAL

Available positional items:
  NAME VAL
    NAME           name help
    VAL            val help

Available options:
    -v, --verbose
    -h, --help     Prints help information
",
  )
}

#[test]
fn fallback_display_simple_arg() -> Result<(), impl Debug> {
  let parser = long("a")
    .help("help for a")
    .argument("NUM")
    .fallback(42)
    .display_fallback()
    .to_options();

  stdout(
    &parser,
    &["--help"],
    "\
Usage: [--a=NUM]

Available options:
        --a=NUM  help for a
                 [default: 42]
    -h, --help   Prints help information
",
  )
}

#[test]
fn fallback_display_simple_pos() -> Result<(), impl Debug> {
  let parser = positional("NUM")
    .help("help for pos")
    .fallback(42)
    .display_fallback()
    .to_options();

  stdout(
    &parser,
    &["--help"],
    "\
Usage: [NUM]

Available positional items:
    NUM         help for pos
                [default: 42]

Available options:
    -h, --help  Prints help information
",
  )
}

#[test]
fn fallback_display_tuple() -> Result<(), impl Debug> {
  #[derive(Copy, Clone, Debug, Eq, PartialEq)]
  struct Pair(u32, u32);
  impl Display for Pair {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
      write!(f, "Pair {}, {}", self.0, self.1)
    }
  }

  let item_a = long("a").help("help for a").argument("NUM");
  let item_b = long("b").help("help for b").argument("NUM");
  let parser = construct!(item_a, item_b)
    .map(|(left, right)| Pair(left, right))
    .fallback(Pair(42, 333))
    .display_fallback()
    .to_options();

  stdout(
    &parser,
    &["--help"],
    "\
Usage: [--a=NUM --b=NUM]

Available options:
        --a=NUM  help for a
        --b=NUM  help for b
                 [default: Pair 42, 333]
    -h, --help   Prints help information
",
  )
}

#[test]
fn fallback_display_no_help() -> Result<(), impl Debug> {
  let parser = long("a").argument("NUM").fallback(42).display_fallback().to_options();

  stdout(
    &parser,
    &["--help"],
    "\
Usage: [--a=NUM]

Available options:
        --a=NUM
                 [default: 42]
    -h, --help   Prints help information
",
  )
}

#[test]
fn env_fallback_visible() -> Result<(), impl Debug> {
  let fonts_dir = long("fonts")
    .env("OIKOS_FONTS")
    .help("Load fonts from this directory")
    .argument::<String>("DIR")
    .optional();

  let system_fonts = long("system-fonts")
    .env("OIKOS_SYSTEM_FONTS")
    .help("Search for additional fonts in system directories")
    .switch();
  let parser = construct!(fonts_dir, system_fonts).to_options();

  stdout(
    &parser,
    &["--help"],
    "\
Usage: [--fonts=DIR] [--system-fonts]

Available options:
        --fonts=DIR     Load fonts from this directory
                        [env: OIKOS_FONTS]
        --system-fonts  Search for additional fonts in system directories
                        [env: OIKOS_SYSTEM_FONTS]
    -h, --help          Prints help information
",
  )
}

#[test]
fn fallback_format_simple_arg() -> Result<(), impl Debug> {
  let parser = long("a")
    .help("help for a")
    .argument("NUM")
    .fallback(42)
    .format_fallback(|i, f| write!(f, "**{i}**"))
    .to_options();

  stdout(
    &parser,
    &["--help"],
    "\
Usage: [--a=NUM]

Available options:
        --a=NUM  help for a
                 [default: **42**]
    -h, --help   Prints help information
",
  )
}

#[test]
fn nested_group_help() -> Result<(), impl Debug> {
  let item_a = short('a').switch().group_help("inner");
  let item_b = short('b').switch();

  let parser = construct!(item_a, item_b).group_help("outer").to_options();

  stdout(
    &parser,
    &["--help"],
    "\
Usage: [-a] [-b]

outer
    -a
    -b

Available options:
    -h, --help  Prints help information
",
  )
}

#[test]
fn with_group_help() -> Result<(), impl Debug> {
  let item_a = short('a').help("option a").switch();
  let item_b = short('b').help("option b").switch();
  let item_c = short('c').help("option c").switch();

  let ab = construct!(item_a, item_b).with_group_help(|meta| {
    let mut title = Doc::default();
    title.emphasis("Uses either of those ");
    title.meta(meta, false);
    title
  });
  let parser = construct!(ab, item_c).to_options();

  stdout(
    &parser,
    &["--help"],
    "\
Usage: [-a] [-b] [-c]

Uses either of those [-a] [-b]
    -a          option a
    -b          option b

Available options:
    -c          option c
    -h, --help  Prints help information
",
  )?;

  parses(&parser, &["-a", "-c"], ((true, false), true))
}

#[test]
fn custom_help_and_version() -> Result<(), impl Debug> {
  let halp = short('H').long("halp").help("halps you");
  let release = short('v').long("release").help("prints release id");
  let item_a = short('a').switch();
  let parser = item_a.to_options().help_parser(halp).version_parser(release);

  stderr(&parser, &["--help"], "`--help` is not expected in this context")?;

  stdout(
    &parser,
    &["--halp"],
    "Usage: [-a]\n\nAvailable options:\n    -a\n    -H, --halp  halps you\n",
  )
}

/// Require the help of the switch `-a, --<long_name>` to list the options this way
fn lists_switch_named(long_name: &'static str, options: &str) -> Checked<bool> {
  let parser = short('a').long(long_name).help("A").switch().to_options();
  stdout(&parser, &["--help"], &format!("Usage: [-a]\n\nAvailable options:\n{options}"))
}

#[test]
fn various_name_lengths_under() -> Result<(), impl Debug> {
  lists_switch_named(
    "123456789012345",
    "    -a, --123456789012345  A\n    -h, --help             Prints help information\n",
  )
}

#[test]
fn various_name_lengths_at() -> Result<(), impl Debug> {
  lists_switch_named(
    "1234567890123456",
    "    -a, --1234567890123456  A\n    -h, --help              Prints help information\n",
  )
}

#[test]
fn various_name_lengths_over1() -> Result<(), impl Debug> {
  lists_switch_named(
    "12345678901234567",
    "    -a, --12345678901234567  A\n    -h, --help               Prints help information\n",
  )
}

#[test]
fn various_name_lengths_over2() -> Result<(), impl Debug> {
  lists_switch_named(
    "1234567890123456789",
    "    -a, --1234567890123456789  A\n    -h, --help  Prints help information\n",
  )
}

#[test]
fn adjacent_in_group_lists_only_described_children() -> Result<(), impl Debug> {
  let tag = long("meow").req_flag(());
  let name = positional::<String>("name").help("a");
  let argument = positional::<String>("value").help("b");
  let parser = construct!(tag, name, argument).adjacent().group_help("potato").to_options();
  stdout(
    &parser,
    &["--help"],
    "\
Usage: --meow <name> <value>

potato
  --meow <name> <value>
    <name>      a
    <value>     b

Available options:
    -h, --help  Prints help information
",
  )
}

#[test]
fn adjacent_without_descriptions_is_a_single_row() -> Result<(), impl Debug> {
  let tag = long("meow").req_flag(());
  let name = positional::<String>("name");
  let argument = positional::<String>("value");
  let parser = construct!(tag, name, argument).adjacent().to_options();
  stdout(
    &parser,
    &["--help"],
    "\
Usage: --meow <name> <value>

Available options:
    --meow <name> <value>
    -h, --help  Prints help information
",
  )
}

#[test]
fn help_and_version_newline() -> Result<(), impl Debug> {
  let parser = short('a').switch().to_options().version("1");

  stdout(
    &parser,
    &["--help"],
    "Usage: [-a]\n\nAvailable options:\n    -a\n    -h, --help     Prints help information\n    -V, --version  Prints version \
     information\n",
  )?;

  stdout(&parser, &["--version"], "Version: 1\n")
}

#[test]
fn fallback_to_usage_and_commands() -> Result<(), impl Debug> {
  let parser = pure(())
    .to_options()
    .descr("inner")
    .command("cmd")
    .to_options()
    .descr("outer")
    .fallback_to_usage();

  stdout(
    &parser,
    &["cmd", "--help"],
    "inner\n\nUsage: cmd \n\nAvailable options:\n    -h, --help  Prints help information\n",
  )?;

  stdout(
    &parser,
    &[],
    "outer\n\nUsage: COMMAND ...\n\nAvailable options:\n    -h, --help  Prints help information\n\nAvailable commands:\n    cmd         \
     inner\n",
  )
}
