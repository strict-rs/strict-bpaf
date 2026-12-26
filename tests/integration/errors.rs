//! Error messages.

use std::fmt::Debug;

use bpaf::Bpaf;
use bpaf::Parser as _;
use bpaf::construct;
use bpaf::long;
use bpaf::positional;
use bpaf::pure;
use bpaf::short;

use super::after_switch;
use super::parses;
use super::stderr;
use super::with_switch;

#[test]
fn this_or_that_odd() -> Result<(), impl Debug> {
  let item_a = short('a').req_flag(());
  let item_b = short('b').req_flag(());
  let ab = construct!(item_a, item_b);
  let another_a = short('a').req_flag(());
  let item_c = short('c').req_flag(());
  let cd = construct!(another_a, item_c);
  let parser = construct!([ab, cd]).to_options();

  stderr(&parser, &["-a", "-b", "-c"], "`-c` cannot be used at the same time as `-b`")
}

#[test]
fn no_argument() -> Result<(), impl Debug> {
  let parser = with_switch(short('a').argument::<i32>("N"), '2');

  parses(&parser, &["-a", "-42"], (-42, false))?;

  //    let r = parser.run_inner(&["-a", "-4"])).unwrap();
  //    assert_eq!(r, (-4, flse));

  // can we restore this?
  // "`-a` requires an argument `N`, got a flag `-2`, try `-a=-2` to use it as an argument"
  stderr(&parser, &["-a", "-2"], "`-a` requires an argument `N`")
}

#[test]
fn empty_option_values_retain_their_spelling() -> Result<(), impl Debug> {
  let parser = short('a').long("amount").argument::<usize>("A").to_options();
  stderr(
    &parser,
    &["-a", ""],
    "couldn't parse `-a \"\"`: cannot parse integer from empty string",
  )?;
  stderr(
    &parser,
    &["-a="],
    "couldn't parse `-a=\"\"`: cannot parse integer from empty string",
  )?;
  stderr(
    &parser,
    &["--amount", ""],
    "couldn't parse `--amount \"\"`: cannot parse integer from empty string",
  )?;
  stderr(
    &parser,
    &["--amount="],
    "couldn't parse `--amount=\"\"`: cannot parse integer from empty string",
  )
}

#[test]
fn empty_positional_is_independent_of_a_preceding_switch() -> Result<(), impl Debug> {
  let parser = after_switch('v', positional::<usize>("A"));
  let message = "couldn't parse `\"\"`: cannot parse integer from empty string";
  stderr(&parser, &[""], message)?;
  stderr(&parser, &["-v", ""], message)?;
  stderr(&parser, &["--", ""], message)
}

#[test]
fn cannot_be_used_partial_arg() -> Result<(), impl Debug> {
  let item_a = short('a').req_flag(10);
  let item_b = short('b').argument::<usize>("ARG");
  let parser = construct!([item_a, item_b]).to_options();

  // TODO - error message can be improved...
  stderr(&parser, &["-b", "-a"], "`-b` is not expected in this context")?;

  stderr(&parser, &["-a", "-b"], "`-b` is not expected in this context")
}

#[test]
fn better_error_with_enum() -> Result<(), impl Debug> {
  #[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
  #[bpaf(options)]
  enum Foo {
    Alpha,
    Beta,
    Gamma,
  }

  stderr(
    &foo(),
    &["--alpha", "--beta"],
    "`--beta` cannot be used at the same time as `--alpha`",
  )?;

  stderr(
    &foo(),
    &["--alpha", "--gamma"],
    "`--gamma` cannot be used at the same time as `--alpha`",
  )?;

  stderr(
    &foo(),
    &["--beta", "--gamma"],
    "`--gamma` cannot be used at the same time as `--beta`",
  )?;

  stderr(
    &foo(),
    &["--alpha", "--beta", "--gamma"],
    "`--beta` cannot be used at the same time as `--alpha`",
  )
}

#[test]
fn guard_message() -> Result<(), impl Debug> {
  let parser = short('a').argument::<u32>("N").guard(|n| *n <= 10_u32, "too high").to_options();

  stderr(&parser, &["-a", "30"], "`30`: too high")
}

#[test]
fn strict_positional_argument() -> Result<(), impl Debug> {
  let item_a = short('a').argument::<usize>("N");
  let parser = item_a.to_options();

  stderr(&parser, &["-a", "--", "10"], "`-a` requires an argument `N`")
}

#[test]
fn not_expected_at_all() -> Result<(), impl Debug> {
  let item_a = short('a').switch();
  let parser = item_a.to_options();

  stderr(&parser, &["--megapotato"], "`--megapotato` is not expected in this context")?;

  stderr(&parser, &["megapotato"], "`megapotato` is not expected in this context")
}

#[test]
fn cannot_be_used_twice() -> Result<(), impl Debug> {
  let parser = after_switch('a', short('b').switch().many());

  stderr(
    &parser,
    &["-a", "-b", "-a"],
    "argument `-a` cannot be used multiple times in this context",
  )?;

  stderr(
    &parser,
    &["-a", "-a"],
    "argument `-a` cannot be used multiple times in this context",
  )?;

  stderr(&parser, &["-abba"], "argument `-a` cannot be used multiple times in this context")
}

#[test]
fn should_not_split_adjacent_options() -> Result<(), impl Debug> {
  let item_a = short('a').req_flag(0);
  let item_b = pure(()).to_options().command("hello");
  let parser = construct!(item_a, item_b).to_options();
  stderr(&parser, &["-ahello"], "no such flag: `-ahello`, did you mean `hello`?")
}

#[test]
fn should_not_split_adjacent_ambig_options() -> Result<(), impl Debug> {
  let a1 = short('a').req_flag(0);
  let a2 = short('a').argument::<usize>("x");
  let item_a = construct!([a2, a1]);
  let item_c = pure(()).to_options().command("hello");
  let parser = construct!(item_a, item_c).to_options();

  stderr(
    &parser,
    &["-a=hello"],
    "expected `COMMAND ...`, got `hello`. Pass `--help` for usage information",
  )?;

  stderr(
    &parser,
    &["-ahello"],
    "app supports `-a` as both an option and an option-argument, try to split `-ahello` into individual\noptions (-a -h ..) or use \
     `-a=hello` syntax to disambiguate",
  )?;

  // this one is okay, try to parse -a as argument - it fails because "hello" is not a number, then
  // try to parse -a as a flag - this works
  parses(&parser, &["-a", "hello"], (0, ()))
}

#[test]
fn adjacent_option_complains_to() -> Result<(), impl Debug> {
  let parser = short('a').argument::<usize>("A").to_options();

  // TODO - this should point to the whole "-ayam" thing
  stderr(&parser, &["-ayam"], "couldn't parse `yam`: invalid digit found in string")
}

#[test]
fn some_pos_with_invalid_flag() -> Result<(), impl Debug> {
  let parser = after_switch('a', positional::<usize>("B").some("Want B"));

  stderr(&parser, &["-c", "12"], "`-c` is not expected in this context")?;

  stderr(&parser, &["12", "-c"], "`-c` is not expected in this context")
}

#[test]
fn pos_with_invalid_arg() -> Result<(), impl Debug> {
  let item_a = short('a').argument::<usize>("A").optional();
  let item_b = positional::<usize>("B");
  let parser = construct!(item_a, item_b).to_options();

  stderr(&parser, &["-c", "12"], "`-c` is not expected in this context")?;

  stderr(&parser, &["12", "-c"], "`-c` is not expected in this context")?;

  stderr(&parser, &["-c", "t"], "couldn't parse `t`: invalid digit found in string")?;

  stderr(&parser, &["t", "-c"], "couldn't parse `t`: invalid digit found in string")
}

#[test]
fn strictly_positional_help() -> Result<(), impl Debug> {
  let parser = long("hhhh").switch().to_options();

  stderr(&parser, &["--", "--help"], "`--help` is not expected in this context")
}

#[test]
fn hidden_required_field_is_valid_but_strange() -> Result<(), impl Debug> {
  let parser = short('a').req_flag(()).hide().to_options();

  stderr(
    &parser,
    &[],
    "parser requires an extra flag, argument or parameter, but its name is hidden by the author",
  )
}

#[test]
fn guard_on_fallback() -> Result<(), impl Debug> {
  let parser = short('a')
    .argument::<usize>("A")
    .fallback(10)
    .guard(|number| *number < 10, "too big")
    .to_options();
  stderr(&parser, &[], "check failed: too big")
}

#[test]
fn two_required_fields_first_missing() -> Result<(), impl Debug> {
  let item_a = long("a").argument::<u32>("A");
  let item_b = long("b").argument::<u32>("B");
  let parser = construct!(item_a, item_b).to_options();
  stderr(&parser, &["--b", "1"], "expected `--a=A`, pass `--help` for usage information")
}

#[test]
fn used_only_once_is_more_important_error() -> Result<(), impl Debug> {
  let format = long("format").switch();
  let sort = long("sort").switch();
  let filter = long("filter").switch();
  let opts = construct!(format, sort, filter,).to_options();

  stderr(
    &opts,
    &["--filter", "--filter"],
    "argument `--filter` cannot be used multiple times in this context",
  )?;

  stderr(
    &opts,
    &["--sort", "--sort"],
    "argument `--sort` cannot be used multiple times in this context",
  )
}

#[test]
fn argument_missing_value_or_else_enum() -> Result<(), impl Debug> {
  // <flox/flox#3411>
  let edit_manifest = long("file").argument::<String>("FILE").optional();

  let rename = long("name").argument::<String>("NAME").map(Some);

  let parser = construct!([edit_manifest, rename]).to_options();
  stderr(&parser, &["--name"], "`--name` requires an argument `NAME`")
}

#[test]
fn argument_missing_value_or_else_winner_consumed() -> Result<(), impl Debug> {
  // When the winning branch DID consume the flag, the error should NOT propagate.
  // `--name` as a switch vs `--name` as an argument.
  let flag_parser = long("name").switch();
  let arg_parser = long("name").argument::<String>("NAME").map(|_| false);
  let parser = construct!([flag_parser, arg_parser]).to_options();
  parses(&parser, &["--name"], true)
}

#[test]
fn argument_missing_value_with_catch() -> Result<(), impl Debug> {
  // .optional().catch() should not swallow NoArgument - the user explicitly
  // provided the flag, so the missing value should always be reported.
  let name = long("name").argument::<String>("NAME").optional().catch();
  let file = long("file").argument::<String>("FILE").optional();
  let parser = construct!(name, file).to_options();
  stderr(&parser, &["--name"], "`--name` requires an argument `NAME`")
}
