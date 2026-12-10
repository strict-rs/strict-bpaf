//! Usage lines.

use bpaf::Bpaf;
use bpaf::Doc;
use bpaf::OptionParser;
use bpaf::Parser;
use bpaf::any;
use bpaf::construct;
use bpaf::positional;
use bpaf::pure;
use bpaf::short;
use strict_test_support::ComparisonFailure;
use strict_test_support::ensure_eq;

use super::after_switch;

/// Result of comparing the first line of a help message
type UsageCheck = Result<(), ComparisonFailure<Option<String>, Option<String>>>;

/// Require this usage line in a help message
fn usage<T>(parser: &OptionParser<T>, expected: &str) -> UsageCheck {
  let failure = parser.run_inner(&["--help"]).err();
  let help = failure.and_then(|message| message.into_stdout().ok());
  let shown = help.and_then(|text| text.lines().next().map(str::to_owned));
  ensure_eq(shown, Some(format!("Usage: {expected}")), "usage line describes the parser").map(drop)
}

/// Parser for `-a -b | -c -d`
fn ab_or_cd() -> impl Parser<((), ())> {
  let item_a = short('a').req_flag(());
  let item_b = short('b').req_flag(());
  let item_c = short('c').req_flag(());
  let item_d = short('d').req_flag(());
  let ab = construct!(item_a, item_b);
  let cd = construct!(item_c, item_d);
  construct!([ab, cd])
}

#[test]
fn optional_group_meta() -> UsageCheck {
  let item_a = short('a').argument::<String>("A");
  let item_b = short('b').argument::<String>("B");
  let parser = construct!(item_a, item_b).optional().to_options();

  usage(&parser, "[-a=A -b=B]")
}

#[test]
fn sensors_many() -> UsageCheck {
  let item_a = short('a').argument::<String>("A");
  let item_b = short('b').argument::<String>("B");
  let parser = construct!(item_a, item_b).many().to_options();
  usage(&parser, "[-a=A -b=B]...")
}

#[test]
fn sensors_some() -> UsageCheck {
  let item_a = short('a').argument::<String>("A");
  let item_b = short('b').argument::<String>("B");
  let parser = construct!(item_a, item_b).some("want some sensors").to_options();
  usage(&parser, "(-a=A -b=B)...")
}

#[test]
fn many_arg() -> UsageCheck {
  let parser = short('a').argument::<String>("A").many().to_options();
  usage(&parser, "[-a=A]...")
}

#[test]
fn some_arg() -> UsageCheck {
  let parser = short('a').argument::<String>("A").some("ARG").to_options();
  usage(&parser, "-a=A...")
}

#[test]
fn many_switch() -> UsageCheck {
  let parser = short('a').switch().many().to_options();
  usage(&parser, "[-a]...")
}

#[test]
fn some_switch() -> UsageCheck {
  let parser = short('a').switch().some("ARG").to_options();
  usage(&parser, "[-a]...")
}

#[test]
fn optional_req_select() -> UsageCheck {
  let item_a = short('a').req_flag(());
  let item_b = short('b').req_flag(());
  let parser = construct!([item_a, item_b]).optional().to_options();

  usage(&parser, "[-a | -b]")
}

#[test]
fn single_optional_req_select() -> UsageCheck {
  let item_a = short('a').req_flag(());
  let parser = construct!([item_a]).optional().to_options();

  usage(&parser, "[-a]")
}

#[test]
fn fallback_req_select() -> UsageCheck {
  let item_a = short('a').req_flag(());
  let item_b = short('b').req_flag(());
  let parser = construct!([item_a, item_b]).fallback(()).to_options();

  usage(&parser, "[-a | -b]")
}

#[test]
fn single_fallback_req_select() -> UsageCheck {
  let item_a = short('a').req_flag(());
  let parser = construct!([item_a]).fallback(()).to_options();

  usage(&parser, "[-a]")
}

#[test]
fn optional_argument_select() -> UsageCheck {
  let item_a = short('a').argument::<String>("A");
  let item_b = short('b').argument::<String>("B");
  let parser = construct!([item_a, item_b]).optional().to_options();

  usage(&parser, "[-a=A | -b=B]")
}

#[test]
fn commands_no_fallback_meta() -> UsageCheck {
  let item_a = pure(()).to_options().command("a");
  let item_b = pure(()).to_options().command("b");
  let parser = construct!([item_a, item_b]).to_options();

  usage(&parser, "COMMAND ...")
}

#[test]
fn commands_and_fallback_meta() -> UsageCheck {
  let item_a = pure(()).to_options().command("a");
  let item_b = pure(()).to_options().command("b");
  let parser = construct!([item_a, item_b]).fallback(()).to_options();

  usage(&parser, "[COMMAND ...]")
}

#[test]
fn command_no_fallback() -> UsageCheck {
  let item_a = pure(()).to_options().command("a");
  let parser = item_a.to_options();

  usage(&parser, "COMMAND ...")
}

#[test]
fn command_and_fallback_meta() -> UsageCheck {
  let item_a = pure(()).to_options().command("a");
  let parser = item_a.fallback(()).to_options();

  usage(&parser, "[COMMAND ...]")
}

#[test]
fn requierd_select() -> UsageCheck {
  let item_a = short('a').req_flag(());
  let item_b = short('b').req_flag(());
  let parser = construct!([item_a, item_b]).to_options();

  usage(&parser, "(-a | -b)")
}

#[test]
fn requierd_and() -> UsageCheck {
  let item_a = short('a').req_flag(());
  let item_b = short('b').req_flag(());
  let parser = construct!(item_a, item_b).to_options();

  usage(&parser, "-a -b")
}

#[test]
fn required_or_and() -> UsageCheck {
  usage(&ab_or_cd().to_options(), "(-a -b | -c -d)")
}

#[test]
fn required_one_many() -> UsageCheck {
  let item_a = short('a').req_flag(());
  let item_b = short('b').req_flag(());
  let parser = construct!(item_a, item_b).many().to_options();
  usage(&parser, "[-a -b]...")
}

#[test]
fn optional_one_many() -> UsageCheck {
  let item_a = short('a').req_flag(());
  let item_b = short('b').req_flag(());
  let parser = construct!(item_a, item_b).optional().many().to_options();
  usage(&parser, "[-a -b]...")
}

#[test]
fn required_or_many() -> UsageCheck {
  let abcd = ab_or_cd();
  let item_e = pure(((), ()));
  let f = pure(((), ()));
  let ef = construct!([item_e, f]);
  let parser = construct!([abcd, ef]).many().to_options();
  usage(&parser, "[-a -b | -c -d]...")
}

#[test]
fn no_actual_arguments_also_works() -> UsageCheck {
  let parser = pure(true).to_options();

  usage(&parser, "")
}

#[test]
fn a_or_b() -> UsageCheck {
  let item_a = short('a').long("aaa").argument::<String>("A");
  let item_b = short('b').long("bbb").argument::<String>("B");
  let parser = construct!([item_a, item_b]).to_options();
  usage(&parser, "(-a=A | -b=B)")
}

#[test]
fn some_req_flag() -> UsageCheck {
  let parser = short('a').req_flag(()).some("some").to_options();
  usage(&parser, "-a...")
}

#[test]
fn a_or_b_and_c() -> UsageCheck {
  let item_a = short('a').long("aaa").argument::<String>("A");
  let item_b = short('b').long("bbb").argument::<String>("B");
  let ab = construct!([item_a, item_b]);
  let item_c = positional::<String>("C");
  let parser = construct!(ab, item_c).to_options();
  usage(&parser, "(-a=A | -b=B) C")
}

#[test]
fn a_or_b_opt() -> UsageCheck {
  let item_a = short('a').long("aaa").argument::<String>("A");
  let item_b = short('b').long("bbb").argument::<String>("B");
  let parser = construct!([item_a, item_b]).optional().to_options();
  usage(&parser, "[-a=A | -b=B]")
}

#[test]
fn a_or_b_opt_and_c() -> UsageCheck {
  let item_a = short('a').long("aaa").argument::<String>("A");
  let item_b = short('b').long("bbb").argument::<String>("B");
  let ab = construct!([item_a, item_b]).optional();
  let item_c = positional::<String>("C");
  let parser = construct!(ab, item_c).to_options();
  usage(&parser, "[-a=A | -b=B] C")
}

#[test]
fn any_in_adjacent() -> UsageCheck {
  let item_a = short('a').req_flag(());
  let item_b = any("A", Some);
  let parser: OptionParser<((), i64)> = construct!(item_a, item_b).adjacent().to_options();

  usage(&parser, "-a A")
}

#[test]
fn positionals_in_branches_are_okay() -> UsageCheck {
  let item_a = short('a').argument::<String>("A");
  let item_b = short('b').argument::<String>("B");
  let item_c = positional::<String>("C");
  let item_d = positional::<String>("D");

  let ac = construct!(item_a, item_c);
  let bd = construct!(item_b, item_d);
  let parser = construct!([ac, bd]).to_options();
  usage(&parser, "(-a=A C | -b=B D)")
}

#[test]
fn optional_last_of_many() -> UsageCheck {
  let item_a = short('a').req_flag(true);
  let item_b = short('b').req_flag(false);
  let ab = construct!([item_a, item_b]).last().fallback(false);
  let parser = ab.to_options();

  usage(&parser, "[-a | -b]...")
}

#[test]
fn hidden_fallback_branch() -> UsageCheck {
  #[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
  struct Fallback {
    #[bpaf(positional("COMMAND"))]
    name: String,
  }

  #[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
  #[bpaf(options)]
  enum Commands {
    #[bpaf(command)]
    Build,
    Fallback(#[bpaf(external(fallback), hide)] Fallback),
  }

  usage(&commands(), "COMMAND ...")
}

#[test]
fn custom_usage() -> UsageCheck {
  let item_a = short('a').switch();

  let mut buf = Doc::default();
  buf.text("<also takes flag b>");
  let item_b = short('b').switch().custom_usage(buf);

  let parser = construct!(item_a, item_b).to_options();

  usage(&parser, "[-a] <also takes flag b>")
}

#[test]
fn double_strict() -> UsageCheck {
  let item_a = short('a').switch();
  let item_b = positional::<usize>("B").strict();
  let item_c = positional::<usize>("C").strict();
  let parser = construct!(item_a, item_b, item_c).to_options();
  usage(&parser, "[-a] -- B C")
}

#[test]
fn optional_strict() -> UsageCheck {
  let parser = positional::<usize>("A").strict().optional().to_options();
  usage(&parser, "-- [A]")
}

#[test]
fn many_strict() -> UsageCheck {
  let parser = after_switch('a', positional::<usize>("B").strict().many());
  usage(&parser, "[-a] -- [B]...")
}

#[test]
fn quadruple_strict() -> UsageCheck {
  let item_a = short('a').switch();
  let item_b = positional::<usize>("B").strict();
  let item_c = positional::<usize>("C").strict();
  let abc = construct!(item_a, item_b, item_c);

  let item_d = short('d').switch();
  let item_e = positional::<usize>("E").strict();
  let f = positional::<usize>("F").strict();
  let def = construct!(item_d, item_e, f);

  let parser = construct!([abc, def]).to_options();
  usage(&parser, "([-a] -- B C | [-d] -- E F)")
}

#[test]
fn quadruple_strict_many() -> UsageCheck {
  let item_a = short('a').switch();
  let item_b = positional::<usize>("B").strict().many();
  let ab = construct!(item_a, item_b);

  let item_d = short('d').switch();
  let f = positional::<usize>("F").strict().many();
  let df = construct!(item_d, f);

  let parser = construct!([ab, df]).to_options();
  usage(&parser, "([-a] -- [B]... | [-d] -- [F]...)")
}
