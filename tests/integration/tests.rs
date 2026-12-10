//! Everything without a module of its own.

use std::convert::Infallible;
use std::fmt::Debug;

use bpaf::Doc;
use bpaf::OptionParser;
use bpaf::Parser;
use bpaf::any;
use bpaf::cargo_helper;
use bpaf::construct;
use bpaf::fail;
use bpaf::long;
use bpaf::positional;
use bpaf::pure;
use bpaf::short;

use super::Checked;
use super::parses;
use super::stderr;
use super::stdout;

#[test]
fn construct_with_fn() -> Result<(), impl Debug> {
  #[derive(Clone, Debug, PartialEq, Eq)]
  struct Opts {
    item_a:  bool,
    item_b:  bool,
    count_c: u32,
  }

  fn item_a() -> impl Parser<bool> {
    short('a').switch()
  }

  fn count_c() -> impl Parser<u32> {
    short('c').flag(1, 0)
  }

  let item_b = short('b').switch();

  let parser = construct!(Opts { item_a(), item_b, count_c() }).to_options();
  stdout(
    &parser,
    &["--help"],
    "\
Usage: [-a] [-b] [-c]

Available options:
    -a
    -b
    -c
    -h, --help  Prints help information
",
  )?;

  parses(&parser, &["-b", "-c"], Opts {
    item_a:  false,
    item_b:  true,
    count_c: 1,
  })
}

#[test]
fn simple_two_optional_flags() -> Result<(), impl Debug> {
  let item_a = short('a').long("AAAAA").switch();
  let item_b = short('b').switch();
  let x = construct!(item_a, item_b);
  let decorated = x.to_options().descr("this is a test");

  // no version information given - no version field generated
  stderr(&decorated, &["-a", "-V"], "`-V` is not expected in this context")?;

  // accept only one copy of -a
  stderr(
    &decorated,
    &["-a", "-a"],
    "argument `-a` cannot be used multiple times in this context",
  )?;

  stdout(
    &decorated,
    &["-h"],
    "\
this is a test

Usage: [-a] [-b]

Available options:
    -a, --AAAAA
    -b
    -h, --help   Prints help information
",
  )
}

#[test]
fn simple_two_optional_flags_with_one_hidden() -> Result<(), impl Debug> {
  let item_a = short('a').long("AAAAA").switch();
  let item_b = short('b').switch().hide();
  let decorated = construct!(item_a, item_b).to_options().descr("this is a test");

  // no version information given - no version field generated
  stderr(&decorated, &["-a", "-V"], "`-V` is not expected in this context")?;

  // accepts only one copy of -a
  stderr(
    &decorated,
    &["-a", "-a"],
    "argument `-a` cannot be used multiple times in this context",
  )?;

  stdout(
    &decorated,
    &["-h"],
    "\
this is a test

Usage: [-a]

Available options:
    -a, --AAAAA
    -h, --help   Prints help information
",
  )
}

/// Require `parser` to show the version `1.0`, and help with the line `usage` and the flags `-a`,
/// `-b`, and `-c`
fn shows_abc_and_version<T: PartialEq>(parser: &OptionParser<T>, usage: &str) -> Checked<T> {
  // version help requires version meta
  stdout(parser, &["-V"], "Version: 1.0\n")?;

  // help is always generated
  let help = format!(
    "\
Usage: {usage}

Available options:
    -a
    -b
    -c
    -h, --help     Prints help information
    -V, --version  Prints version information
"
  );
  stdout(parser, &["-h"], &help)
}

#[test]
fn either_of_three_required_flags() -> Result<(), impl Debug> {
  let item_a = short('a').req_flag(());
  let item_b = short('b').req_flag(());
  let item_c = short('c').req_flag(());
  let decorated = construct!([item_a, item_b, item_c]).to_options().version("1.0");

  shows_abc_and_version(&decorated, "(-a | -b | -c)")?;

  // must specify one of the required flags
  stderr(&decorated, &[], "expected `-a`, `-b`, or more, pass `--help` for usage information")
}

#[test]
fn either_of_two_required_flags_and_one_optional() -> Result<(), impl Debug> {
  let item_a = short('a').req_flag(true);
  let item_b = short('b').req_flag(false);
  let item_c = short('c').switch();
  let decorated = construct!([item_a, item_b, item_c]).to_options().version("1.0");

  shows_abc_and_version(&decorated, "(-a | -b | [-c])")?;

  // fallback to default
  parses(&decorated, &[], false)
}

#[test]
fn fallback_with_ok() -> Result<(), impl Debug> {
  let parser = short('a').argument("ARG").fallback_with::<_, &str>(|| Ok(10_u32)).to_options();

  parses(&parser, &["-a", "1"], 1)?;

  parses(&parser, &[], 10)
}

#[test]
fn fallback_with_err() -> Result<(), impl Debug> {
  let parser = short('a')
    .argument::<u32>("ARG")
    .fallback_with::<_, &str>(|| Err("nope"))
    .to_options();

  parses(&parser, &["-a", "1"], 1)?;

  stderr(&parser, &["-a", "x"], "couldn't parse `x`: invalid digit found in string")?;

  stderr(&parser, &[], "nope")
}

#[test]
fn default_arguments() -> Result<(), impl Debug> {
  let item_a = short('a').argument::<i32>("ARG").fallback(42);
  let decorated = item_a.to_options();

  stdout(
    &decorated,
    &["-h"],
    "\
Usage: [-a=ARG]

Available options:
    -a=ARG
    -h, --help  Prints help information
",
  )?;

  stderr(&decorated, &["-a", "x12"], "couldn't parse `x12`: invalid digit found in string")?;

  stderr(&decorated, &["-a"], "`-a` requires an argument `ARG`")
}

#[test]
fn parse_errors() -> Result<(), impl Debug> {
  let decorated = short('a').argument::<i32>("ARG").to_options();

  stderr(&decorated, &["-a", "123x"], "couldn't parse `123x`: invalid digit found in string")?;

  stderr(
    &decorated,
    &["-b", "123x"],
    "expected `-a=ARG`, got `-b`. Pass `--help` for usage information",
  )?;

  stderr(&decorated, &["-a", "123", "-b"], "`-b` is not expected in this context")
}

#[test]
fn custom_usage() -> Result<(), impl Debug> {
  let item_a = short('a').long("long").argument::<String>("ARG");
  let parser = item_a.to_options().usage("Usage: -a <ARG> or --long <ARG>");
  stdout(
    &parser,
    &["--help"],
    "\
Usage: -a <ARG> or --long <ARG>

Available options:
    -a, --long=ARG
    -h, --help      Prints help information
",
  )
}

#[test]
fn long_usage_string() -> Result<(), impl Debug> {
  let item_a = short('a').long("a-very-long-flag-with").argument::<String>("ARG");
  let item_b = short('b').long("b-very-long-flag-with").argument::<String>("ARG");
  let item_c = short('c').long("c-very-long-flag-with").argument::<String>("ARG");
  let item_d = short('d').long("d-very-long-flag-with").argument::<String>("ARG");
  let item_e = short('e').long("e-very-long-flag-with").argument::<String>("ARG");
  let f = short('f').long("f-very-long-flag-with").argument::<String>("ARG");

  let parser = construct!(item_a, item_b, item_c, item_d, item_e, f).to_options();

  stdout(
    &parser,
    &["--help"],
    "\
Usage: -a=ARG -b=ARG -c=ARG -d=ARG -e=ARG -f=ARG

Available options:
    -a, --a-very-long-flag-with=ARG
    -b, --b-very-long-flag-with=ARG
    -c, --c-very-long-flag-with=ARG
    -d, --d-very-long-flag-with=ARG
    -e, --e-very-long-flag-with=ARG
    -f, --f-very-long-flag-with=ARG
    -h, --help  Prints help information
",
  )?;
  stderr(
    &parser,
    &["-a", "-b"],
    "`-a` requires an argument `ARG`, got a flag `-b`, try `-a=-b` to use it as an argument",
  )
}

#[test]
fn group_help_args() -> Result<(), impl Debug> {
  let item_a = short('a').help("flag A, related to B").switch();
  let item_b = short('b').help("flag B, related to A").switch();
  let item_c = short('c').help("flag C, unrelated").switch();
  let ab = construct!(item_a, item_b).group_help("Explanation applicable for both A and B:");
  let parser = construct!(ab, item_c).to_options();

  stdout(
    &parser,
    &["--help"],
    "\
Usage: [-a] [-b] [-c]

Explanation applicable for both A and B:
    -a          flag A, related to B
    -b          flag B, related to A

Available options:
    -c          flag C, unrelated
    -h, --help  Prints help information
",
  )
}

#[test]
fn group_help_commands() -> Result<(), impl Debug> {
  let item_a = short('a').switch().to_options().command("cmd_a").help("command that does A");
  let item_b = short('a')
    .switch()
    .to_options()
    .command("cmd_b")
    .help("command that does B")
    .boxed();
  let item_c = short('a').switch().to_options().command("cmd_c").help("command that does C");
  let group = construct!([item_a, item_b]).group_help("Explanation applicable for both A and B:");

  let parser = construct!([group, item_c]).to_options();

  stdout(
    &parser,
    &["--help"],
    "\
Usage: COMMAND ...

Explanation applicable for both A and B:
    cmd_a       command that does A
    cmd_b       command that does B

Available options:
    -h, --help  Prints help information

Available commands:
    cmd_c       command that does C
",
  )
}

#[test]
fn from_several_alternatives_pick_more_meaningful() -> Result<(), impl Debug> {
  let item_a = short('a').req_flag(());
  let item_b = short('b').req_flag(());
  let item_c = short('c').req_flag(());
  let parser = construct!([item_a, item_b, item_c]).to_options();

  stderr(&parser, &["-a", "-b"], "`-b` cannot be used at the same time as `-a`")?;

  stderr(&parser, &["-b", "-a"], "`-a` cannot be used at the same time as `-b`")?;

  stderr(&parser, &["-c", "-a"], "`-a` cannot be used at the same time as `-c`")?;

  stderr(&parser, &["-a", "-c"], "`-c` cannot be used at the same time as `-a`")?;

  stderr(&parser, &["-c", "-b", "-a"], "`-b` cannot be used at the same time as `-c`")
}

#[test]
fn subcommands() -> Result<(), impl Debug> {
  let bar = short('b').switch();

  let bar_cmd = bar.to_options().descr("This is local info").command("bar");

  let parser = bar_cmd.to_options().descr("This is global info");

  stdout(
    &parser,
    &["--help"],
    "\
This is global info

Usage: COMMAND ...

Available options:
    -h, --help  Prints help information

Available commands:
    bar         This is local info
",
  )?;

  stdout(
    &parser,
    &["bar", "--help"],
    "\
This is local info

Usage: bar [-b]

Available options:
    -b
    -h, --help  Prints help information
",
  )
}

#[test]
fn multiple_aliases() -> Result<(), impl Debug> {
  let item_a = short('a').short('b').short('c').req_flag(());
  let parser = item_a.to_options();

  stdout(
    &parser,
    &["--help"],
    "\
Usage: -a

Available options:
    -a
    -h, --help  Prints help information
",
  )?;
  parses(&parser, &["-a"], ())?;
  parses(&parser, &["-b"], ())?;
  parses(&parser, &["-c"], ())
}

mod git {
  use std::path::PathBuf;

  use bpaf::OptionParser;
  use bpaf::Parser as _;
  use bpaf::construct;
  use bpaf::long;
  use bpaf::positional;
  use bpaf::short;

  use super::Debug;
  use super::stderr;
  use super::stdout;

  #[derive(Debug, Clone, Eq, PartialEq)]
  enum Opt {
    Fetch {
      dry_run:    bool,
      all:        bool,
      repository: String,
    },
    Add {
      interactive: bool,
      all:         bool,
      files:       Vec<PathBuf>,
    },
  }

  fn setup() -> OptionParser<Opt> {
    let dry_run = long("dry_run").switch();
    let all = long("all").switch();
    let repository = positional::<String>("SRC").fallback("origin".to_owned());
    let fetch = construct!(Opt::Fetch {
      dry_run,
      all,
      repository
    });
    let fetch_inner = fetch.to_options().descr("fetches branches from remote repository");
    let fetch_cmd = fetch_inner.command("fetch");

    let interactive = short('i').switch();
    let add_all = long("all").switch();
    let files = positional::<PathBuf>("FILE").many();
    let add = construct!(Opt::Add {
      interactive,
      all(add_all),
      files
    });
    let add_inner = add.to_options().descr("add files to the staging area");
    let add_cmd = add_inner.command("add");

    construct!([fetch_cmd, add_cmd])
      .to_options()
      .descr("The stupid content tracker")
  }

  #[test]
  fn no_command() -> Result<(), impl Debug> {
    let parser = setup();

    stderr(&parser, &[], "expected `COMMAND ...`, pass `--help` for usage information")
  }

  #[test]
  fn root_help() -> Result<(), impl Debug> {
    let parser = setup();
    stdout(
      &parser,
      &["--help"],
      "\
The stupid content tracker

Usage: COMMAND ...

Available options:
    -h, --help  Prints help information

Available commands:
    fetch       fetches branches from remote repository
    add         add files to the staging area
",
    )
  }

  #[test]
  fn fetch_help() -> Result<(), impl Debug> {
    let parser = setup();
    stdout(
      &parser,
      &["fetch", "--help"],
      "\
fetches branches from remote repository

Usage: fetch [--dry_run] [--all] [SRC]

Available options:
        --dry_run
        --all
    -h, --help     Prints help information
",
    )
  }

  #[test]
  fn add_help() -> Result<(), impl Debug> {
    let parser = setup();
    stdout(
      &parser,
      &["add", "--help"],
      "\
add files to the staging area

Usage: add [-i] [--all] [FILE]...

Available options:
    -i
        --all
    -h, --help  Prints help information
",
    )
  }
}

#[test]
fn arg_bench() -> Result<(), impl Debug> {
  use std::path::PathBuf;

  #[derive(Clone, Debug, PartialEq, Eq)]
  struct AppArgs {
    number:     u32,
    opt_number: Option<u32>,
    width:      u32,
    input:      Vec<PathBuf>,
  }

  let number = long("number").help("Sets a number\nin two lines").argument::<u32>("number");

  let opt_number = long("opt-number")
    .help("Sets an optional number")
    .argument::<u32>("opt-number")
    .optional();

  let width = long("width")
    .help("Sets width")
    .argument::<u32>("width")
    .guard(|n| *n > 0, "Width must be positive")
    .fallback(10);

  let input = positional::<PathBuf>("INPUT").many();

  let parser = construct!(AppArgs {
    number,
    opt_number,
    width,
    input
  })
  .to_options();

  parses(&parser, &["--number", "42", "foo", "foo2"], AppArgs {
    number:     42,
    opt_number: None,
    width:      10,
    input:      vec![PathBuf::from("foo"), PathBuf::from("foo2")],
  })?;

  parses(&parser, &["--number", "42"], AppArgs {
    number:     42,
    opt_number: None,
    width:      10,
    input:      Vec::new(),
  })
}

#[test]
fn simple_cargo_helper() -> Result<(), impl Debug> {
  let item_a = short('a').long("AAAAA").help("two lines\nof help").switch();
  let item_b = short('b').switch();
  let parser = construct!(item_a, item_b);
  let decorated = cargo_helper("simple", parser).to_options().descr("this is a test");

  // cargo run variant
  parses(&decorated, &["-a"], (true, false))?;

  // cargo simple variant
  parses(&decorated, &["simple", "-b"], (false, true))?;

  stderr(
    &decorated,
    &["-a", "-a"],
    "argument `-a` cannot be used multiple times in this context",
  )?;

  stdout(
    &decorated,
    &["-h"],
    "\
this is a test

Usage: [-a] [-b]

Available options:
    -a, --AAAAA  two lines of help
    -b
    -h, --help   Prints help information
",
  )
}

#[test]
fn long_path_in_construct() -> Result<(), impl Debug> {
  let item_a = short('a').switch();
  let relative = construct!(std::option::Option::Some(item_a)).to_options();

  let item_b = short('b').switch();
  let absolute = construct!(::std::option::Option::Some(item_b)).to_options();

  parses(&relative, &["-a"], Some(true))?;
  parses(&absolute, &[], Some(false))
}

#[test]
fn default_plays_nicely_with_command() -> Result<(), impl Debug> {
  #[derive(Debug, Clone, Default, Eq, PartialEq)]
  enum Foo {
    Foo,
    #[default]
    Bar,
  }

  let cmd = pure(Foo::Foo)
    .to_options()
    .descr("inner")
    .command("foo")
    .help("foo")
    .fallback(Foo::default());

  let parser = cmd.to_options().descr("outer");

  stdout(
    &parser,
    &["foo", "--help"],
    "inner\n\nUsage: foo \n\nAvailable options:\n    -h, --help  Prints help information\n",
  )?;

  stdout(
    &parser,
    &["--help"],
    "\
outer

Usage: [COMMAND ...]

Available options:
    -h, --help  Prints help information

Available commands:
    foo         foo
",
  )
}

#[test]
fn command_with_aliases() -> Result<(), impl Debug> {
  let inner = pure(()).to_options().descr("inner descr");
  let cmd = inner.command("foo").long("bar").short('f').short('b');
  let parser = cmd.to_options().descr("outer");

  stdout(
    &parser,
    &["--help"],
    "\
outer

Usage: COMMAND ...

Available options:
    -h, --help  Prints help information

Available commands:
    foo, f      inner descr
",
  )?;

  stdout(
    &parser,
    &["f", "--help"],
    "inner descr\n\nUsage: foo \n\nAvailable options:\n    -h, --help  Prints help information\n",
  )?;

  // hidden and visible aliases are working
  parses(&parser, &["foo"], ())?;
  parses(&parser, &["f"], ())?;
  parses(&parser, &["bar"], ())?;
  parses(&parser, &["b"], ())?;

  // and "k" isn't a thing
  stderr(
    &parser,
    &["k"],
    "expected `COMMAND ...`, got `k`. Pass `--help` for usage information",
  )
}

#[test]
fn help_for_options() -> Result<(), impl Debug> {
  let item_a = short('a').help("help for\na").switch();
  let item_b = short('c').env("BbBbB").help("help for\nb").argument::<String>("B");
  let item_c = long("bbbbb").env("ccccCCccc").help("help for\nccc").argument::<String>("CCC");
  let parser = construct!(item_a, item_b, item_c).to_options();
  stdout(
    &parser,
    &["--help"],
    "\
Usage: [-a] -c=B --bbbbb=CCC

Available options:
    -a               help for a
    -c=B             help for b
                     [env:BbBbB: N/A]
        --bbbbb=CCC  help for ccc
                     [env:ccccCCccc: N/A]
    -h, --help       Prints help information
",
  )
}

#[test]
fn help_for_commands() -> Result<(), impl Debug> {
  let item_d = pure(()).to_options().command("thing_d").help("help for d\ntwo lines");
  let item_e = pure(())
    .to_options()
    .command("thing_e")
    .short('e')
    .help("help for e\ntwo lines");
  let item_h = pure(()).to_options().command("thing_h");
  let parser = construct!([item_d, item_e, item_h]).to_options();
  stdout(
    &parser,
    &["--help"],
    "\
Usage: COMMAND ...

Available options:
    -h, --help  Prints help information

Available commands:
    thing_d     help for d two lines
    thing_e, e  help for e two lines
    thing_h
",
  )
}

#[test]
fn many_doesnt_panic() -> Result<(), impl Debug> {
  let parser = short('a').switch().many().map(|flags| flags.len()).to_options();
  parses(&parser, &["-aaa"], 3)
}

#[test]
fn some_doesnt_panic() -> Result<(), impl Debug> {
  let parser = short('a').switch().some("").map(|flags| flags.len()).to_options();
  parses(&parser, &["-aaa"], 3)
}

#[test]
fn command_resets_left_head_state() -> Result<(), impl Debug> {
  #[derive(Debug, Eq, PartialEq)]
  enum Foo {
    Bar1 { item_a: u32 },
    Bar2 { item_b: () },
  }

  let item_a = short('a').argument::<u32>("A").fallback(0);
  let item_b = short('b').req_flag(());

  let p1 = construct!(Foo::Bar1 {
    item_a
  });
  let p2 = construct!(Foo::Bar2 {
    item_b
  });
  let cmd = construct!([p1, p2]).to_options().command("cmd").to_options();

  parses(&cmd, &["cmd", "-b"], Foo::Bar2 {
    item_b: ()
  })
}

#[test]
fn command_preserves_custom_failure_message() -> Result<(), impl Debug> {
  let msg = "need more cheese";
  let inner = fail::<()>(msg).to_options();

  stderr(&inner, &[], "need more cheese")?;

  let outer = inner.command("feed").to_options();

  stderr(&outer, &["feed"], "need more cheese")
}

#[test]
fn optional_error_handling() -> Result<(), impl Debug> {
  let parser = short('p').argument::<u32>("P").optional().to_options();

  parses(&parser, &[], None)?;

  parses(&parser, &["-p", "3"], Some(3))?;

  stderr(&parser, &["-p", "pi"], "couldn't parse `pi`: invalid digit found in string")
}

#[test]
fn many_error_handling() -> Result<(), impl Debug> {
  let parser = short('p').argument::<u32>("P").many().to_options();

  parses(&parser, &[], Vec::new())?;

  parses(&parser, &["-p", "3"], vec![3])?;

  stderr(&parser, &["-p", "pi"], "couldn't parse `pi`: invalid digit found in string")
}

#[test]
fn failure_is_not_stupid_1() -> Result<(), impl Debug> {
  let item_a = short('a').argument::<u32>("A");
  let item_b = pure(()).parse::<_, _, String>(|()| Err("nope".to_owned()));
  let parser = construct!(item_a, item_b).to_options();

  stderr(&parser, &["-a", "42"], "couldn't parse: nope")
}

#[test]
fn failure_is_not_stupid_2() -> Result<(), impl Debug> {
  let item_a = short('a').argument::<u32>("A");
  let item_b = short('b').argument::<u32>("B");
  let parser = construct!(item_a, item_b)
    .parse::<_, (), String>(|_| Err("nope".to_owned()))
    .to_options();

  stderr(&parser, &["-a", "42", "-b", "42"], "couldn't parse: nope")
}

#[test]
fn no_fallback_out_of_command_parser() -> Result<(), impl Debug> {
  let alt1 = positional::<String>("NAME").to_options().command("cmd");
  let alt2 = pure(String::new());
  let parser = construct!([alt1, alt2]).to_options();

  stderr(&parser, &["cmd"], "expected `NAME`, pass `--help` for usage information")?;

  parses(&parser, &["cmd", "a"], "a".to_owned())?;

  parses(&parser, &[], String::new())
}

#[test]
fn did_you_mean_switch() -> Result<(), impl Debug> {
  let item_a = short('f').long("flag").switch();
  let item_b = short('p').long("plag").switch();
  let parser = construct!([item_a, item_b]).to_options();

  stderr(&parser, &["--fla"], "no such flag: `--fla`, did you mean `--flag`?")?;

  stderr(&parser, &["flag"], "no such command or positional: `flag`, did you mean `--flag`?")?;

  stderr(&parser, &["--pla"], "no such flag: `--pla`, did you mean `--plag`?")?;

  stderr(&parser, &["--p"], "no such flag: `--p` (with two dashes), did you mean `-p`?")
}

#[test]
fn did_you_mean_req_flag() -> Result<(), impl Debug> {
  let parser = long("flag").req_flag(()).to_options();
  stderr(&parser, &["--fla"], "no such flag: `--fla`, did you mean `--flag`?")
}

#[test]
fn did_you_mean_argument() -> Result<(), impl Debug> {
  let parser = long("flag").argument::<String>("VAL").to_options();

  stderr(&parser, &["--fla"], "no such flag: `--fla`, did you mean `--flag`?")?;

  stderr(&parser, &["--flg=hellop"], "no such flag: `--flg`, did you mean `--flag`?")
}

#[test]
fn did_you_mean_command() -> Result<(), impl Debug> {
  let parser = pure(()).to_options().command("command").short('c').to_options();

  stderr(
    &parser,
    &["comman"],
    "no such command or positional: `comman`, did you mean `command`?",
  )?;

  stderr(&parser, &["--comman"], "no such flag: `--comman`, did you mean `command`?")
}

#[test]
fn did_you_mean_two_and_arguments() -> Result<(), impl Debug> {
  let item_a = long("flag").switch();
  let item_b = long("parameter").switch();
  let parser = cargo_helper("cmd", construct!(item_a, item_b)).to_options();

  stderr(
    &parser,
    &["--flag", "--parametr"],
    "no such flag: `--parametr`, did you mean `--parameter`?",
  )?;

  stderr(
    &parser,
    &["--flag", "--paramet=value"],
    "no such flag: `--paramet`, did you mean `--parameter`?",
  )?;

  stderr(&parser, &["--parameter", "--flg"], "no such flag: `--flg`, did you mean `--flag`?")?;

  stderr(&parser, &["--fla"], "no such flag: `--fla`, did you mean `--flag`?")
}

#[test]
fn did_you_mean_two_or_arguments() -> Result<(), impl Debug> {
  let item_a = long("flag").switch();
  let item_b = long("parameter").switch();
  let parser = cargo_helper("cmd", construct!([item_a, item_b])).to_options();

  stderr(&parser, &["--fla"], "no such flag: `--fla`, did you mean `--flag`?")?;

  stderr(
    &parser,
    &["--flag", "--parametr"],
    "no such flag: `--parametr`, did you mean `--parameter`?",
  )?;

  stderr(
    &parser,
    &["--parametr", "--flag"],
    "no such flag: `--parametr`, did you mean `--parameter`?",
  )?;

  stderr(
    &parser,
    &["--parameter", "--flag"],
    "`--flag` cannot be used at the same time as `--parameter`",
  )?;

  stderr(
    &parser,
    &["--flag", "--parameter"],
    "`--parameter` cannot be used at the same time as `--flag`",
  )
}

// problematic steps look something like this:
// - "asm" is parsed as expected
// - "-t x" is consumed as expected
// - parsing of "x" fails
// - ParseWith rollbacks the arguments state - "asm" is back
// - suggestion looks for something it can complain at and finds "asm"
//
// parse/guard failures should "taint" the arguments and disable the suggestion logic

/// Require `-t x` to fail with `error` inside the cargo helper `asm`, with and without `asm` in
/// front
fn target_dir_rejects<T: PartialEq + 'static>(target_dir: impl Parser<T> + 'static, error: &str) -> Checked<(T, bool)> {
  let verbosity = short('v').switch();
  let inner = construct!(target_dir, verbosity);
  let parser = cargo_helper("asm", inner).to_options();

  stderr(&parser, &["asm", "-t", "x"], error)?;

  stderr(&parser, &["-t", "x"], error)
}

#[test]
fn cargo_show_asm_issue_guard() -> Result<(), impl Debug> {
  target_dir_rejects(short('t').argument::<String>("T").guard(|_| false, "nope"), "`x`: nope")
}

#[test]
fn cargo_show_asm_issue_from_str() -> Result<(), impl Debug> {
  target_dir_rejects(
    short('t').argument::<usize>("T"),
    "couldn't parse `x`: invalid digit found in string",
  )
}

#[test]
fn cargo_show_asm_issue_parse() -> Result<(), impl Debug> {
  let target_dir = short('t')
    .argument::<String>("T")
    .parse::<_, (), String>(|_| Err("nope".to_owned()));

  target_dir_rejects(target_dir, "couldn't parse `x`: nope")
}

// problematic case looks something like this:
// "asm" is consumed
// "--fla" is not consumed, but the output is not tainted
// parser fails and arguments are restored.

#[test]
fn cargo_show_asm_issue_unknown_switch() -> Result<(), impl Debug> {
  let target = long("flag").switch();

  let verbosity = short('v').switch();
  let parser = cargo_helper("asm", construct!(target, verbosity)).to_options();

  stderr(&parser, &["asm", "--fla"], "no such flag: `--fla`, did you mean `--flag`?")?;

  stderr(&parser, &["--fla"], "no such flag: `--fla`, did you mean `--flag`?")
}

#[test]
fn did_you_mean_inside_command() -> Result<(), impl Debug> {
  let item_a = long("flag").switch();
  let item_b = long("parameter").switch();
  let parser = construct!([item_a, item_b]).to_options().command("cmd").to_options();

  stderr(
    &parser,
    &["--fla"],
    "expected `COMMAND ...`, got `--fla`. Pass `--help` for usage information",
  )?;

  stderr(&parser, &["cmd", "--fla"], "no such flag: `--fla`, did you mean `--flag`?")?;

  stderr(
    &parser,
    &["cmd", "--flag", "--parametr"],
    "no such flag: `--parametr`, did you mean `--parameter`?",
  )?;

  stderr(
    &parser,
    &["cmd", "--parametr", "--flag"],
    "no such flag: `--parametr`, did you mean `--parameter`?",
  )?;

  stderr(
    &parser,
    &["cmd", "--parameter", "--flag"],
    "`--flag` cannot be used at the same time as `--parameter`",
  )?;

  stderr(
    &parser,
    &["cmd", "--flag", "--parameter"],
    "`--parameter` cannot be used at the same time as `--flag`",
  )
}

#[test]
fn combine_flags_by_order() -> Result<(), impl Debug> {
  let item_a = short('a').req_flag(true);
  let item_b = short('A').req_flag(false);
  let parser = construct!([item_a, item_b]).many().to_options();

  parses(&parser, &["-a", "-A", "-A", "-A", "-a"], vec![true, false, false, false, true])
}

#[test]
fn parse_many_errors_positional() -> Result<(), impl Debug> {
  let parser = positional::<u32>("N").many().to_options();

  parses(&parser, &["1", "2", "3"], vec![1, 2, 3])?;

  stderr(&parser, &["1", "2", "x"], "couldn't parse `x`: invalid digit found in string")
}

/// Require `parser` to gather the numbers of every `-p` and to fail on the first that isn't a
/// number
fn gathers_numbers(parser: &OptionParser<Vec<u32>>) -> Checked<Vec<u32>> {
  parses(parser, &["-p", "1", "-p", "2"], vec![1, 2])?;

  stderr(parser, &["-p", "1", "-p", "x"], "couldn't parse `x`: invalid digit found in string")
}

#[test]
fn parse_collect_flag() -> Result<(), impl Debug> {
  gathers_numbers(&short('p').argument::<u32>("N").collect::<Vec<_>>().to_options())
}

#[test]
fn parse_many_errors_flag() -> Result<(), impl Debug> {
  gathers_numbers(&short('p').argument::<u32>("N").many().to_options())
}

#[test]
fn command_with_req_parameters() -> Result<(), impl Debug> {
  let parser = positional::<String>("X")
    .to_options()
    .command("cmd")
    .fallback(String::new())
    .to_options();

  stderr(&parser, &["cmd"], "expected `X`, pass `--help` for usage information")
}

#[test]
fn suggestion_for_equals_1() -> Result<(), impl Debug> {
  let parser = short('p').long("par").argument::<String>("P").to_options();

  stderr(
    &parser,
    &["-p", "--bar"],
    "`-p` requires an argument `P`, got a flag `--bar`, try `-p=--bar` to use it as an argument",
  )?;

  stderr(
    &parser,
    &["--par", "--bar"],
    "`--par` requires an argument `P`, got a flag `--bar`, try `--par=--bar` to use it as an argument",
  )?;

  stderr(
    &parser,
    &["--par", "--bar=baz"],
    "`--par` requires an argument `P`, got a flag `--bar=baz`, try `--par=--bar=baz` to use it as an\nargument",
  )
}

#[test]
fn double_dash_is_pos_only_just_once() -> Result<(), impl Debug> {
  let parser = positional::<String>("POS").many().to_options();

  parses(&parser, &["--"], Vec::<String>::new())?;

  parses(&parser, &["--", "--"], vec!["--".to_owned()])
}

#[test]
fn reject_fbar() -> Result<(), impl Debug> {
  let parser = short('f').argument::<String>("F").to_options();

  stderr(&parser, &["-fbar", "baz"], "`baz` is not expected in this context")?;

  parses(&parser, &["-fbar"], "bar".to_owned())
}

/// Require the help of the switch `-p` to show the custom usage line `hey [-p]`
fn shows_custom_usage(parser: &OptionParser<bool>) -> Checked<bool> {
  stdout(
    parser,
    &["--help"],
    "Usage: hey [-p]\n\nAvailable options:\n    -p\n    -h, --help  Prints help information\n",
  )
}

#[test]
fn custom_usage_override_fixed() -> Result<(), impl Debug> {
  shows_custom_usage(&short('p').switch().to_options().usage("Usage: hey [-p]"))
}

#[test]
fn custom_usage_override_with_fn() -> Result<(), impl Debug> {
  let parser = short('p').switch().to_options().with_usage(|usage| {
    let mut buf = Doc::default();
    buf.text("Usage: hey ");
    buf.doc(&usage);
    buf
  });
  shows_custom_usage(&parser)
}

/// Value of `-a`, a number if it parses as one and text otherwise
#[derive(Debug, Clone, Eq, PartialEq)]
enum Parsed {
  /// `-a` is a number.
  U32(u32),
  /// `-a` is anything else.
  Str(String),
}

#[test]
fn catch_works() -> Result<(), impl Debug> {
  let a_n = short('a').argument("A").map(Parsed::U32).optional().catch();
  let a_s = short('a').argument("A").map(Parsed::Str).hide().optional();
  let parser = construct!([a_n, a_s]).to_options();

  parses(&parser, &["-a", "1"], Some(Parsed::U32(1)))?;

  parses(&parser, &["-a", "x1"], Some(Parsed::Str("x1".to_owned())))
}

#[test]
fn sneaky_command() -> Result<(), impl Debug> {
  #[derive(Debug, Eq, PartialEq)]
  enum Cmd {
    Hello(bool),
    Flag(bool),
  }
  let cmd = short('f').switch().to_options().command("hello").map(Cmd::Hello);
  let item_b = short('f').switch().map(Cmd::Flag);

  let sneaky = true;

  let maybe_cmd = if sneaky {
    construct!(cmd)
  } else {
    let nope = fail("no sneaky");
    construct!(nope)
  };
  let parser = construct!([maybe_cmd, item_b]).to_options();

  parses(&parser, &["hello"], Cmd::Hello(false))
}

#[test]
fn default_for_many() -> Result<(), impl Debug> {
  let parser = positional::<String>("ROOTS")
    .many()
    .map(|items| {
      if items.is_empty() {
        vec![String::from(".")]
      } else {
        items
      }
    })
    .to_options();

  parses(&parser, &[], vec![String::from(".")])
}

#[test]
fn parse_option_catch() -> Result<(), impl Debug> {
  let a1 = short('a').argument("N").map(Parsed::U32).optional().catch();
  let a2 = short('a').argument("S").map(Parsed::Str).optional().catch();
  let parser = construct!([a1, a2]).to_options();

  parses(&parser, &["-a", "10"], Some(Parsed::U32(10)))?;

  parses(&parser, &["-a", "x"], Some(Parsed::Str("x".to_owned())))?;

  parses(&parser, &[], None)
}

#[test]
fn parse_some_catch() -> Result<(), impl Debug> {
  let a1 = short('a').argument("N").map(Parsed::U32).some("A").catch().hide();
  let a2 = short('a').argument("S").map(Parsed::Str).some("A").catch().hide();
  let parser = construct!([a1, a2]).to_options();

  parses(&parser, &["-a", "10"], vec![Parsed::U32(10)])?;

  parses(&parser, &["-a", "x"], vec![Parsed::Str("x".to_owned())])?;

  stderr(&parser, &[], "A")
}

#[test]
fn empty_struct() -> Result<(), impl Debug> {
  #[derive(Debug, Clone, Eq, PartialEq)]
  struct Foo;
  let parser = construct!(Foo {}).to_options();

  parses(&parser, &[], Foo)?;

  stdout(
    &parser,
    &["--help"],
    "Usage: \n\nAvailable options:\n    -h, --help  Prints help information\n",
  )
}

#[test]
fn empty_tuple() -> Result<(), impl Debug> {
  let parser = construct!(String::new()).to_options();

  parses(&parser, &[], String::new())?;

  stdout(
    &parser,
    &["--help"],
    "Usage: \n\nAvailable options:\n    -h, --help  Prints help information\n",
  )
}

#[test]
fn strange_short_option() -> Result<(), impl Debug> {
  let parser = short('O').argument::<String>("ARG").to_options();
  parses(&parser, &["-Obits=2048"], "bits=2048".to_owned())
}

#[test]
fn optional_bool_states() -> Result<(), impl Debug> {
  let parser = short('a').switch().optional().to_options();

  parses(&parser, &["-a"], Some(true))?;

  parses(&parser, &[], Some(false))
}

#[test]
fn fancy_negative() -> Result<(), impl Debug> {
  let item_a = short('a').req_flag(());
  let item_b = any("A", Some::<i32>);
  let ab = construct!(item_a, item_b).adjacent().map(|x| x.1);

  let item_c = short('c').argument::<usize>("C").fallback(42);

  let parser = construct!(ab, item_c).to_options();

  parses(&parser, &["-a", "-10"], (-10, 42))?;

  parses(&parser, &["-a=-20", "-c", "110"], (-20, 110))?;

  // rendering is not great once you start inventing fancy combinations and don't provide help
  stdout(
    &parser,
    &["--help"],
    "\
Usage: -a A [-c=C]

Available options:
  -a A

    -c=C
    -h, --help  Prints help information
",
  )
}

#[test]
fn option_requires_other_option1() -> Result<(), impl Debug> {
  let item_a = short('a').switch();
  let item_b = short('b').argument::<String>("B");
  let parser = construct!(item_a, item_b).optional().to_options();

  stderr(&parser, &["-a"], "expected `-b=B`, pass `--help` for usage information")
}

#[test]
fn option_requires_other_option2() -> Result<(), impl Debug> {
  let item_a = short('a').switch();
  let item_b = short('b').argument::<String>("B");
  let parser = construct!(item_b, item_a).optional().to_options();

  stderr(&parser, &["-a"], "expected `-b=B`, pass `--help` for usage information")
}

#[test]
fn default_for_some() -> Result<(), impl Debug> {
  let parser = positional::<u32>("ROOTS")
    .some("msg")
    .fallback_with(|| Ok::<_, Infallible>(vec![1, 2, 3]))
    .to_options();

  parses(&parser, &[], vec![1, 2, 3])
}

#[test]
fn adjacent_anywhere_needs_to_consume_something() -> Result<(), impl Debug> {
  let item_a = short('a').switch();
  let item_b = short('b').switch();
  let parser = construct!(item_a, item_b).adjacent().to_options();

  parses(&parser, &["-a"], (true, false))?;

  parses(&parser, &["-b"], (false, true))
}

#[test]
fn fallback_for_some() -> Result<(), impl Debug> {
  let item_a = short('a').argument::<u32>("ARG").some("potatoes").fallback(vec![1, 2, 3]);
  let parser = item_a.to_options();

  parses(&parser, &["-a", "1"], vec![1])?;

  parses(&parser, &[], vec![1, 2, 3])
}

#[test]
fn flag_like_commands() -> Result<(), impl Debug> {
  let item_a = short('a').req_flag(1).to_options().command("--add");
  let item_b = short('b').req_flag(2).to_options().command("remove");
  let parser = construct!([item_a, item_b]).to_options();

  parses(&parser, &["--add", "-a"], 1)?;

  parses(&parser, &["remove", "-b"], 2)?;

  stdout(
    &parser,
    &["--help"],
    "Usage: COMMAND ...\n\nAvailable options:\n    -h, --help  Prints help information\n\nAvailable commands:\n    --add\n    remove\n",
  )?;

  stdout(
    &parser,
    &["--add", "--help"],
    "Usage: --add -a\n\nAvailable options:\n    -a\n    -h, --help  Prints help information\n",
  )
}
