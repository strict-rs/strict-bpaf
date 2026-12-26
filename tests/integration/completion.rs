//! Dynamic shell completion.

use std::fmt::Debug;

use bpaf::Args;
use bpaf::Bpaf;
use bpaf::OptionParser;
use bpaf::Parser;
use bpaf::RawShellComp;
use bpaf::ShellComp;
use bpaf::construct;
use bpaf::long;
use bpaf::positional;
use bpaf::pure;
use bpaf::short;

use super::Checked;
use super::Message;
use super::after_switch;
use super::check;
use super::completes;

/// Required flag `-b`, which the tests below mix with a positional item that the shell completes
fn flag_b() -> impl Parser<usize> {
  short('b').help("Option b").req_flag(10)
}

/// Argument `-b`, which the tests below mix with a positional item that the shell completes
fn argument_b() -> impl Parser<usize> {
  short('b').help("Option b").argument::<usize>("HELLO")
}

/// Positional item that the shell completes with file names
fn distance() -> impl Parser<usize> {
  positional::<usize>("DISTANCE").complete_shell(&ShellComp::File {
    mask: None
  })
}

#[test]
fn mixing_shell_and_positional_1_flag_or_pos() -> Result<(), impl Debug> {
  let pos = || {
    positional::<String>("DISTANCE")
      .complete_shell(&ShellComp::File {
        mask: None
      })
      .guard(|text| !text.is_empty(), "unreachable")
      .parse(|text| text.parse::<usize>())
  };

  completes(
    &construct!([flag_b(), pos()]).to_options(),
    &[""],
    "-b\t-b\t\tOption b\n\nFile { mask: None }\n",
  )
}

#[test]
fn mixing_shell_and_positional_2_arg_or_pos() -> Result<(), impl Debug> {
  completes(
    &construct!([argument_b(), distance()]).to_options(),
    &[""],
    "-b\t-b=HELLO\t\tOption b\n\nFile { mask: None }\n",
  )
}

#[test]
fn mixing_shell_and_positional_3_flag_and_pos() -> Result<(), impl Debug> {
  completes(
    &construct!(flag_b(), distance()).to_options(),
    &[""],
    "-b\t-b\t\tOption b\n\nFile { mask: None }\n",
  )
}

#[test]
fn mixing_shell_and_positional_4_arg_and_pos() -> Result<(), impl Debug> {
  completes(
    &construct!(argument_b(), distance()).to_options(),
    &[""],
    "-b\t-b=HELLO\t\tOption b\n\nFile { mask: None }\n",
  )
}

/// Argument `--calculator`
fn calculator() -> impl Parser<String> {
  long("calculator").help("calculator expression").argument::<String>("EXPR")
}

/// Parser for the switches `--avocado`, `--banana`, and `--bananananana` followed by `last`
fn fruit_and(last: impl Parser<String> + 'static) -> OptionParser<(bool, bool, bool, String)> {
  let item_a = short('a').long("avocado").help("Use avocado").switch();
  let item_b = short('b').long("banana").help("Use banana").switch();
  let bb = long("bananananana").help("I'm Batman").switch();
  construct!(item_a, item_b, bb, last).to_options()
}

#[test]
fn static_complete_test_1() -> Result<(), impl Debug> {
  let parser = fruit_and(calculator());

  completes(
    &parser,
    &["--"],
    "\
--avocado\t--avocado\t\tUse avocado
--banana\t--banana\t\tUse banana
--bananananana\t--bananananana\t\tI'm Batman
--calculator\t--calculator=EXPR\t\tcalculator expression\n\n",
  )?;

  completes(&parser, &["-b"], "--banana")?;

  // this used to be disambiguation, not anymore

  completes(&parser, &["-vvvv"], "-vvvv\n")?;

  completes(&parser, &["-v"], "-v\n")?;

  completes(
    &parser,
    &["--b"],
    "\
--banana\t--banana\t\tUse banana
--bananananana\t--bananananana\t\tI'm Batman\n\n",
  )?;

  completes(&parser, &["--a"], "--avocado")?;

  completes(
    &parser,
    &["--banana"],
    "\
--banana\t--banana\t\tUse banana
--bananananana\t--bananananana\t\tI'm Batman\n\n",
  )?;

  completes(&parser, &["--bananan"], "--bananananana")
}

#[test]
fn long_and_short_arguments() -> Result<(), impl Debug> {
  let parser = short('p').long("potato").argument::<String>("POTATO").to_options();

  completes(&parser, &["-p"], "--potato")?;

  completes(&parser, &["-p", ""], "\tPOTATO\t\t\n\n")?;

  completes(&parser, &["-p", "x"], "\tPOTATO\t\t\n\n")
}

#[test]
fn short_command_alias() -> Result<(), impl Debug> {
  let item_a = long("potato").argument::<String>("A").to_options().command("cmd_a").short('a');

  let item_b = long("potato").argument::<String>("A").to_options().command("cmd_b").short('b');
  let parser = construct!([item_a, item_b]).to_options();

  completes(&parser, &["a"], "cmd_a")?;

  completes(&parser, &["cmd_a"], "cmd_a")?;

  completes(&parser, &["b", ""], "--potato")
}

#[test]
fn single_command_completes_to_full() -> Result<(), impl Debug> {
  let parser = short('a').switch().to_options().command("cmd").to_options();

  completes(&parser, &["c"], "cmd")?;

  completes(&parser, &["cmd"], "cmd")
}

#[test]
fn static_complete_test_2() -> Result<(), impl Debug> {
  let item_a = long("potato")
    .argument::<String>("SHAPE")
    .to_options()
    .command("check")
    .short('C')
    .help("check packages");

  let item_b = long("megapotato")
    .argument::<String>("MEGA")
    .to_options()
    .command("clean")
    .help("clean target dir");

  let item_c = long("makan")
    .argument::<String>("BKT")
    .to_options()
    .command("build")
    .short('b')
    .help("build project");

  let parser = construct!([item_a, item_b, item_c]).to_options();

  completes(
    &parser,
    &["c"],
    "\
check\tcheck\t\tcheck packages
clean\tclean\t\tclean target dir\n\n",
  )?;

  completes(&parser, &["check", ""], "--potato")?;

  completes(&parser, &["check"], "check")?;

  completes(&parser, &["C", "--p"], "--potato")?;

  completes(&parser, &["x"], "x\n")?;

  completes(
    &parser,
    &[""],
    "\
check\tcheck\t\tcheck packages
clean\tclean\t\tclean target dir
build\tbuild\t\tbuild project\n\n",
  )?;

  completes(&parser, &["ch"], "check")
}

#[test]
fn static_complete_test_3() -> Result<(), impl Debug> {
  let item_a = long("potato").help("po").argument::<String>("P");
  let item_b = long("banana").help("ba").argument::<String>("B");
  let ab = construct!(item_a, item_b);
  let item_c = long("durian").argument::<String>("D");
  let parser = construct!(ab, item_c).to_options();

  let all = "\
--potato\t--potato=P\t\tpo
--banana\t--banana=B\t\tba
--durian\t--durian=D\t\t\n\n";
  completes(&parser, &[""], all)?;

  completes(&parser, &["-"], all)?;

  completes(&parser, &["--"], all)?;

  completes(&parser, &["--d"], "--durian")
}

#[test]
fn static_complete_test_4() -> Result<(), impl Debug> {
  let item_a = short('a').argument::<String>("A");
  let item_b = short('b').argument::<String>("B");
  let parser = construct!(item_a, item_b).to_options();

  completes(&parser, &["-a", ""], "\tA\t\t\n\n")?;

  completes(&parser, &["-a"], "-a")?;

  let both = "-a\t-a=A\t\t\n-b\t-b=B\t\t\n\n";
  completes(&parser, &[""], both)?;

  completes(&parser, &["-"], both)?;

  completes(&parser, &["--"], "--\n")
}

#[test]
fn static_complete_test_5() -> Result<(), impl Debug> {
  let item_a = short('a').argument::<String>("A");
  let item_b = short('b').argument::<String>("B");
  let item_c = short('c').argument::<String>("C");
  let item_d = short('d').argument::<String>("D");
  let ab = construct!(item_a, item_b);
  let cd = construct!(item_c, item_d);
  let parser = construct!(ab, cd).to_options();

  completes(
    &parser,
    &["-a", "x", ""],
    "\
-b\t-b=B\t\t
-c\t-c=C\t\t
-d\t-d=D\t\t\n\n",
  )?;

  completes(&parser, &["-a", ""], "\tA\t\t\n\n")?;

  completes(&parser, &["-a"], "-a")?;

  let all = "\
-a\t-a=A\t\t
-b\t-b=B\t\t
-c\t-c=C\t\t
-d\t-d=D\t\t\n\n";
  completes(&parser, &[""], all)?;

  completes(&parser, &["-"], all)?;

  completes(&parser, &["--"], "--\n")
}

#[test]
fn static_complete_test_6() -> Result<(), impl Debug> {
  let item_a = short('a').argument::<String>("A").optional();
  let item_b = short('b').argument::<String>("B").many();
  let parser = construct!(item_a, item_b).to_options();

  let both = "-a\t-a=A\t\t\n-b\t-b=B\t\t\n\n";
  completes(&parser, &["-b", "x", ""], both)?;

  completes(&parser, &["-a", ""], "\tA\t\t\n\n")?;

  completes(&parser, &[""], both)?;

  completes(&parser, &["-a", "x", ""], "-b")?;

  completes(&parser, &["-a"], "-a")?;

  completes(&parser, &["-b", ""], "\tB\t\t\n\n")
}

#[test]
fn static_complete_test_7() -> Result<(), impl Debug> {
  let item_a = short('a').help("switch").switch();
  let item_b = positional::<String>("FILE").help("File to use");
  let parser = construct!(item_a, item_b).to_options();

  completes(
    &parser,
    &[""],
    "\
-a\t-a\t\tswitch
\tFILE\t\tFile to use\n\n",
  )?;

  completes(&parser, &["-a", ""], "\tFILE\t\tFile to use\n\n")?;

  completes(&parser, &["-a", "x"], "\tFILE\t\tFile to use\n\n")
}

#[test]
fn static_complete_test_8() -> Result<(), impl Debug> {
  let parser = short('a').long("durian").switch().to_options().command("nom").to_options();

  completes(&parser, &[""], "nom")?;

  completes(&parser, &["nom", ""], "--durian")?;

  completes(&parser, &["nom", "-a"], "--durian")?;

  completes(&parser, &["nom", "-a", ""], "\n")
}

#[test]
fn just_positional() -> Result<(), impl Debug> {
  let parser = positional::<String>("FILE").help("File to use").to_options();

  completes(&parser, &[""], "\tFILE\t\tFile to use\n\n")?;

  completes(&parser, &["xxx"], "\tFILE\t\tFile to use\n\n")
}

/// Values to suggest
const WORDS: [&str; 5] = ["alpha", "beta", "banana", "cat", "durian"];

/// All [`WORDS`] the way the shell gets them without descriptions
const PLAIN_WORDS: &str = "\
alpha\talpha\t\t
beta\tbeta\t\t
banana\tbanana\t\t
cat\tcat\t\t
durian\tdurian\t\t\n\n";

/// All [`WORDS`] the way the shell gets them when every word describes itself
const DESCRIBED_WORDS: &str = "\
alpha\talpha\t\talpha
beta\tbeta\t\tbeta
banana\tbanana\t\tbanana
cat\tcat\t\tcat
durian\tdurian\t\tdurian\n\n";

/// Suggestion with an optional description
type Suggestion<T = &'static str> = (T, Option<T>);

/// Suggest words that start with the input, every word describes itself if asked to
fn suggest<const N: usize>(words: [&'static str; N], described: bool) -> impl Fn(&String) -> Vec<Suggestion> {
  move |input| {
    words
      .into_iter()
      .filter(|word| word.starts_with(input))
      .map(|word| (word, described.then_some(word)))
      .collect()
  }
}

#[test]
fn dynamic_complete_test_1() -> Result<(), impl Debug> {
  let parser = short('a')
    .argument::<String>("ARG")
    .complete(suggest(WORDS, false))
    .to_options();

  completes(
    &parser,
    &["-a", "b"],
    "\
\tARG\t\t
beta\tbeta\t\t
banana\tbanana\t\t\n\n",
  )?;

  completes(&parser, &["-a", "be"], "beta")?;

  completes(&parser, &["-a", "beta"], "beta")?;

  completes(&parser, &[""], "-a")?;

  completes(&parser, &["-a", ""], &format!("\tARG\t\t\n{PLAIN_WORDS}"))
}

#[test]
fn dynamic_complete_test_2() -> Result<(), impl Debug> {
  let parser = short('a').argument::<String>("ARG").to_options();

  completes(&parser, &["-a", "b"], "\tARG\t\t\n\n")
}

#[test]
fn dynamic_complete_test_3() -> Result<(), impl Debug> {
  let parser = fruit_and(calculator().complete(suggest(WORDS, false)));

  completes(
    &parser,
    &["--calculator", ""],
    &format!("\tEXPR\t\tcalculator expression\n{PLAIN_WORDS}"),
  )
}

#[test]
fn dynamic_complete_test_4() -> Result<(), impl Debug> {
  let parser = long("name")
    .argument::<String>("NAME")
    .complete(suggest(WORDS, true))
    .to_options();

  completes(&parser, &["--name", ""], &format!("\tNAME\t\t\n{DESCRIBED_WORDS}"))?;

  completes(&parser, &["--name", "a"], "alpha")
}

#[test]
fn static_with_hide() -> Result<(), impl Debug> {
  let parser = after_switch('a', short('b').switch().hide());

  completes(&parser, &[""], "-a")
}

#[test]
fn static_with_fallback_and_hide() -> Result<(), impl Debug> {
  let item_a = short('a').switch();
  let item_b = short('b').switch().hide();
  let parser = construct!(item_a, item_b).fallback((false, false)).to_options();

  completes(&parser, &[""], "-a")
}

#[test]
fn csample_mystery() -> Result<(), impl Debug> {
  let parser = fruit_and(calculator().complete(suggest(WORDS, false)))
    .descr("Dynamic autocomplete example")
    .footer("footer");

  completes(
    &parser,
    &[""],
    "\
--avocado\t--avocado\t\tUse avocado
--banana\t--banana\t\tUse banana
--bananananana\t--bananananana\t\tI'm Batman
--calculator\t--calculator=EXPR\t\tcalculator expression\n\n",
  )
}

#[test]
fn only_positionals_after_double_dash() -> Result<(), impl Debug> {
  let item_a = short('a').switch();
  let item_b = short('b').switch();
  let item_c = short('c').switch();
  let item_d = positional::<String>("D");
  let parser = construct!(item_a, item_b, item_c, item_d).to_options();

  completes(&parser, &["-a", "--"], "--\n")?;

  completes(&parser, &["-a"], "-a")?;

  completes(
    &parser,
    &["-a", ""],
    "\
-b\t-b\t\t
-c\t-c\t\t
\tD\t\t\n\n",
  )?;

  completes(&parser, &["--", ""], "\tD\t\t\n\n")
}

#[test]
fn many_does_not_duplicate_metadata() -> Result<(), impl Debug> {
  let parser = positional::<String>("D").many().to_options();
  completes(&parser, &["xxx"], "\tD\t\t\n\n")
}

#[test]
fn some_does_not_duplicate_metadata() -> Result<(), impl Debug> {
  let parser = positional::<String>("D").some("").to_options();
  completes(&parser, &["xxx"], "\tD\t\t\n\n")
}

#[test]
fn only_positionals_after_positionals() -> Result<(), impl Debug> {
  let parser = after_switch('a', positional::<String>("D").many());

  completes(
    &parser,
    &[""],
    "\
-a\t-a\t\t
\tD\t\t\n\n",
  )?;

  completes(&parser, &["xxx"], "\tD\t\t\n\n")?;

  completes(&parser, &["xxx", "yyy"], "\tD\t\t\n\n")?;

  completes(&parser, &["xxx", ""], "-a\t-a\t\t\n\tD\t\t\n\n")
}

/// Suggest `word` with the description `<word> description` if it starts with the input
fn suggest_one(word: &'static str) -> impl Fn(&String) -> Vec<Suggestion<String>> {
  move |input| {
    let suggestion = word
      .starts_with(input)
      .then(|| (word.to_owned(), Some(format!("{word} description"))));
    suggestion.into_iter().collect()
  }
}

#[test]
fn positionals_complete_in_order() -> Result<(), impl Debug> {
  let item_a = positional::<String>("A").complete(suggest_one("alpha"));
  let item_b = positional::<String>("B").complete(suggest_one("beta"));
  let parser = construct!(item_a, item_b).to_options();

  completes(&parser, &[""], "alpha")?;

  completes(&parser, &["a"], "alpha")?;

  completes(&parser, &["x"], "\tA\t\t\n\n")?;

  completes(&parser, &["xxx", ""], "beta")?;

  completes(&parser, &["xxx", "b"], "beta")?;

  completes(&parser, &["xxx", "yyy"], "\tB\t\t\n\n")
}

#[test]
fn should_be_able_to_suggest_positional_along_with_non_positionals_flags() -> Result<(), impl Debug> {
  let item_a = short('a').argument::<String>("A").complete(suggest_one("alpha"));
  let item_b = positional::<String>("B").complete(suggest_one("beta"));
  let parser = construct!(item_a, item_b).to_options();

  completes(
    &parser,
    &[""],
    "\
-a\t-a=A\t\t
beta\tbeta\t\tbeta description\n\n",
  )
}

#[test]
fn should_be_able_to_suggest_double_dash() -> Result<(), impl Debug> {
  let item_a = long("arg")
    .argument::<String>("ARG")
    .complete(|_input| vec![("--", None)])
    .optional();

  let parser = construct!(item_a).to_options();

  completes(&parser, &[""], "--arg")?;

  completes(&parser, &["--arg", ""], "--")
}

#[test]
fn non_strict_and_double_dash() -> Result<(), impl Debug> {
  let parser = after_switch('a', positional::<String>("B").non_strict());

  completes(
    &parser,
    &[""],
    "\
-a\t-a\t\t
\tB\t\t\n\n",
  )?;

  completes(&parser, &["--", ""], "\n")
}

#[test]
fn suggest_double_dash_automatically_for_strictly_positional() -> Result<(), impl Debug> {
  let parser = after_switch('a', positional::<String>("B").strict());

  let named = "-a\t-a\t\t\n--\t--\t\tPositional only items after this token\n\n";
  completes(&parser, &[""], named)?;

  completes(&parser, &["-"], named)?;

  completes(&parser, &["--"], "--\n")?;

  completes(&parser, &["--", ""], "\tB\t\t\n\n")
}

#[test]
fn multiple_adjacent_single_letter_vals() -> Result<(), impl Debug> {
  // but not really - test is incomplete
  let item_a = short('a').switch();
  let item_b = short('b').switch();
  let item_c = short('c').switch();
  let parser = construct!(item_a, item_b, item_c).to_options();

  // with no input the right behavior is to suggest all the switches
  completes(&parser, &[""], "-a\t-a\t\t\n-b\t-b\t\t\n-c\t-c\t\t\n\n")?;

  // with a single item present separately we should suggest the remaining two
  completes(&parser, &["-a", ""], "-b\t-b\t\t\n-c\t-c\t\t\n\n")?;

  // trying to complete a pair of flags should dump current state
  completes(&parser, &["-ab"], "-ab\n")?;

  // with a single valid item we should suggest it
  completes(&parser, &["-ab", ""], "-c")

  // Completing a group of flags one at a time isn't supported. It would need a way to represent
  // adding -v to -f to get -fv: pretty printed value is -v, substitution is -fv. Bash doesn't
  // complete short flags in combination either.
}

#[test]
fn ambiguity_no_resolve() -> Result<(), impl Debug> {
  let a0 = short('a').switch().count();
  let a1 = short('a').argument::<usize>("AAAAAA");
  let parser = construct!([a0, a1]).to_options();

  completes(&parser, &["-aaa"], "-aaa\n")
}

#[test]
fn ambiguity_to_flags() -> Result<(), impl Debug> {
  let parser = short('a').switch().many().to_options();

  completes(&parser, &["-aaa"], "-aaa\n")
}

#[test]
fn short_argument_variants() -> Result<(), impl Debug> {
  let parser = short('a').argument::<String>("META").to_options();
  completes(&parser, &["-a=aa"], "\tMETA\t\t\n\n")?;

  completes(&parser, &["-a", "aa"], "\tMETA\t\t\n\n")?;

  completes(&parser, &["-aaa"], "\tMETA\t\t\n\n")
}

#[test]
fn long_argument_variants() -> Result<(), impl Debug> {
  let parser = long("alpha")
    .argument::<String>("META")
    .complete(suggest_one("beta"))
    .to_options();

  completes(&parser, &["--alpha=beta"], "--alpha=beta")?;

  completes(&parser, &["--alpha", "Regina"], "\tMETA\t\t\n\n")
}

#[test]
fn zsh_style_completion_visible() -> Result<(), impl Debug> {
  let item_a = short('a')
    .long("argument")
    .help("this is an argument")
    .argument::<String>("ARG");
  let item_b = short('b').argument::<String>("BANANA");
  let parser = construct!(item_a, item_b).group_help("items").to_options();

  completes(
    &parser,
    &[""],
    "\
--argument\t--argument=ARG\titems\tthis is an argument
-b\t-b=BANANA\titems\t\n\n",
  )
}

#[test]
fn zsh_many_positionals() -> Result<(), impl Debug> {
  let parser = positional::<String>("POS").many().to_options();

  completes(&parser, &[""], "\tPOS\t\t\n\n")?;

  completes(&parser, &["p"], "\tPOS\t\t\n\n")
}

#[test]
fn zsh_help_single_line_only() -> Result<(), impl Debug> {
  let item_a = short('a').help("hello world").argument::<String>("X");
  let item_b = short('b').help("hello from switch").switch();
  let parser = construct!(item_a, item_b).to_options();

  completes(
    &parser,
    &[""],
    "\
-a\t-a=X\t\thello world
-b\t-b\t\thello from switch\n\n",
  )
}

#[test]
fn completion_preserves_the_entire_first_line() -> Result<(), impl Debug> {
  let first = "Choose a configuration file from the project directory or a parent directory containing the project settings";
  let help = format!("{first}   \n\nThis paragraph belongs in full help.");
  let item_a = short('a').help(help.as_str()).argument::<String>("X");
  let item_b = short('b').switch();
  let parser = construct!(item_a, item_b).to_options();
  completes(&parser, &[""], &format!("-a\t-a=X\t\t{first}\n-b\t-b\t\t\n\n"))
}

#[test]
fn shell_help_single_line_only() -> Result<(), impl Debug> {
  let item_a = short('a').help("hello 1\n\nworld").argument::<String>("X");
  let item_b = short('b').help("hello 2\n\nworld").argument::<String>("Y");
  let parser = construct!(item_a, item_b).to_options();

  completes(
    &parser,
    &[""],
    "\
-a\t-a=X\t\thello 1
-b\t-b=Y\t\thello 2\n\n",
  )
}

#[test]
fn derive_decorations() -> Result<(), impl Debug> {
  #[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
  /// == Cargo options
  struct CargoOpts {
    /// optimize
    release: bool,
    /// pick target
    target:  String,
  }

  #[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
  /// == Application options
  struct AppOpts {
    /// pick focus
    focus:  String,
    /// inline rust
    inline: bool,
  }

  #[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
  #[bpaf(options)]
  struct Opts {
    #[bpaf(external)]
    cargo_opts: CargoOpts,
    #[bpaf(external)]
    app_opts:   AppOpts,
  }

  let parser = opts();

  completes(
    &parser,
    &[""],
    "\
--release\t--release\t== Cargo options\toptimize
--target\t--target=ARG\t== Cargo options\tpick target
--focus\t--focus=ARG\t== Application options\tpick focus
--inline\t--inline\t== Application options\tinline rust\n\n",
  )
}

#[test]
fn zsh_complete_info() -> Result<(), impl Debug> {
  fn foo(_input: &String) -> Vec<(&'static str, Option<&'static str>)> {
    vec![("hello", Some("word")), ("sample", None)]
  }
  let parser = short('a').argument::<String>("X").complete(foo).to_options();

  completes(&parser, &[""], "-a")?;

  completes(&parser, &["-"], "-a")?;

  completes(
    &parser,
    &["-a", ""],
    "\
\tX\t\t
hello\thello\t\tword
sample\tsample\t\t\n\n",
  )
}

#[test]
fn pair_of_positionals() -> Result<(), impl Debug> {
  // with positional items only current item should make suggestions, not both...
  let item_a = positional::<String>("A").complete(suggest(WORDS, false));
  let item_b = positional::<String>("B").complete(suggest(["auto", "mala"], false));
  let parser = construct!(item_a, item_b).to_options();

  completes(&parser, &["a"], "alpha")?;

  completes(&parser, &["alpha", "a"], "auto")
}

#[test]
fn double_dash_as_positional() -> Result<(), impl Debug> {
  let parser = positional::<String>("P")
    .help("Help")
    .complete(suggest(WORDS, false))
    .to_options();

  completes(&parser, &["--", "a"], "alpha")?;

  completes(&parser, &["a"], "alpha")?;

  completes(&parser, &["-"], "-\n")?;

  completes(&parser, &["--"], "--\n")?;

  completes(&parser, &["x"], "\tP\t\tHelp\n\n")
}

#[test]
fn strict_positional_completion() -> Result<(), impl Debug> {
  let item_a = long("arg").switch();
  let item_p = positional::<String>("S")
    .strict()
    .complete(|_| vec![("--hello".to_owned(), None)]);
  let parser = construct!(item_a, item_p).to_options();

  completes(
    &parser,
    &["--"],
    "\
--arg\t--arg\t\t
--hello\t--hello\t\t\n\n",
  )?;

  completes(&parser, &["--a"], "--arg")?;

  completes(&parser, &["--", ""], "--hello")?;

  completes(&parser, &["--", "--h"], "--hello")
}

#[test]
fn avoid_inserting_metavars() -> Result<(), impl Debug> {
  let parser = short('a').argument::<String>("A").to_options();

  completes(&parser, &[""], "-a")?;

  completes(&parser, &["-a", ""], "\tA\t\t\n\n")
}

#[test]
fn shell_dir_completion() -> Result<(), impl Debug> {
  let parser = short('a')
    .argument::<String>("FILE")
    .complete_shell(&ShellComp::Dir {
      mask: None
    })
    .to_options();

  completes(&parser, &["-a", ""], "\nDir { mask: None }\n")
}

/// Different code for every shell
static GREETINGS: RawShellComp = RawShellComp {
  bash:   "echo bash",
  zsh:    "echo zsh",
  fish:   "echo fish",
  elvish: "echo elvish",
};

/// Ask to complete `-a` with the value handled by the shell, in the format of one of shells
fn asks_shell(op: &ShellComp, revision: usize, value: &'static str, expected: &str) -> Checked<String> {
  let parser = short('a').argument::<String>("ARG").complete_shell(op).to_options();
  let words = ["-a", value];
  let args = Args::from(words.as_slice()).set_comp(revision);
  check(&parser, args, Err(Message::Completion(expected.to_owned())))
}

#[test]
fn raw_shell_completion_reaches_its_own_shell() -> Result<(), impl Debug> {
  let raw = ShellComp::Raw(&GREETINGS);
  asks_shell(
    &raw,
    0,
    "",
    "\nRaw { bash: \"echo bash\", zsh: \"echo zsh\", fish: \"echo fish\", elvish: \"echo elvish\" }\n",
  )?;
  asks_shell(&raw, 7, "", "echo zsh\nlocal -a descr\n")?;
  asks_shell(&raw, 8, "", "echo bash\n")?;
  asks_shell(&raw, 10, "", "echo fish\n")?;
  asks_shell(&raw, 11, "", "echo elvish\n")
}

#[test]
fn fish_completes_files_and_directories() -> Result<(), impl Debug> {
  let files = ShellComp::File {
    mask: None
  };
  let masked = ShellComp::File {
    mask: Some("*.rs")
  };
  let directories = ShellComp::Dir {
    mask: None
  };
  asks_shell(&files, 10, "", "__fish_complete_path (commandline -ct)\n")?;
  let filtered = "__fish_complete_path (commandline -ct) | string match --regex --entire -- '(?:/|\\\\.(?:rs))(?:\\\\t|$)'\n";
  asks_shell(&masked, 10, "", filtered)?;
  asks_shell(&directories, 10, "", "__fish_complete_directories (commandline -ct)\n")?;
  asks_shell(&ShellComp::Nothing, 10, "", "")
}

#[test]
fn elvish_completes_files_and_directories() -> Result<(), impl Debug> {
  let files = ShellComp::File {
    mask: None
  };
  let directories = ShellComp::Dir {
    mask: None
  };
  let listed = "use re; edit:complete-filename 'src' | each {|found| if (re:match '' $found[stem]) { edit:complex-candidate \
                ''$found[stem] &code-suffix=$found[code-suffix] &display=$found[display] } }\n";
  asks_shell(&files, 11, "src", listed)?;
  asks_shell(&directories, 11, "src", &listed.replace("re:match ''", "re:match '/$'"))?;
  asks_shell(&ShellComp::Nothing, 11, "src", "")
}

#[test]
fn elvish_keeps_the_name_in_front_of_a_file() -> Result<(), impl Debug> {
  let parser = long("file")
    .argument::<String>("FILE")
    .complete_shell(&ShellComp::File {
      mask: None
    })
    .to_options();
  let expected = "use re; edit:complete-filename 'src' | each {|found| if (re:match '' $found[stem]) { edit:complex-candidate \
                  '--file='$found[stem] &code-suffix=$found[code-suffix] &display=$found[display] } }\n";
  let args = Args::from(&["--file=src"]).set_comp(11);
  check(&parser, args, Err(Message::Completion(expected.to_owned())))
}

#[test]
fn fish_completes_names_and_unknown_values() -> Result<(), impl Debug> {
  let parser = short('a').help("It's a value").argument::<String>("ARG").to_options();
  let names = "printf '%s\\n' '-a\tIt\\'s a value'\n";
  check(&parser, Args::from(&["-"]).set_comp(10), Err(Message::Completion(names.to_owned())))?;

  // any file can be a value when there's nothing better to suggest
  let files = "__fish_complete_path (commandline -ct)\n";
  check(
    &parser,
    Args::from(&["-a", ""]).set_comp(10),
    Err(Message::Completion(files.to_owned())),
  )
}

#[test]
fn generate_unparseable_items() -> Result<(), impl Debug> {
  let one = pure(()).to_options().command("cone");
  let two = pure(()).to_options().command("ctwo");
  let item_e = short('e').switch();

  let one_e = construct!(item_e, one).map(|x| x.1);
  let parser = construct!([one_e, two]).to_options();

  // passing -e restricts branch with cmd_two
  completes(&parser, &["-e", ""], "cone")?;

  // passing -e restricts branch with cmd_two
  completes(&parser, &["-e", "c"], "cone")?;

  completes(
    &parser,
    &[""],
    "\
-e\t-e\t\t
cone\tcone\t\t
ctwo\tctwo\t\t\n\n",
  )
}

#[test]
fn complete_with_fallback() -> Result<(), impl Debug> {
  let parser = long("name")
    .argument::<String>("NAME")
    .complete(suggest(WORDS, true))
    .parse(|x| x.parse::<u16>())
    .fallback(10)
    .to_options();

  completes(&parser, &["--name", ""], &format!("\tNAME\t\t\n{DESCRIBED_WORDS}"))
}

#[test]
fn mix_of_options_and_positional_completions() -> Result<(), impl Debug> {
  let item_a = short('a')
    .long("arg")
    .help("Alhpa argument")
    .argument("ALPHA")
    .complete(suggest_one("alpha"));
  let item_b = positional("BETA").help("Beta argument").complete(suggest_one("beta"));
  let parser = construct!(item_a, item_b).to_options();

  completes(
    &parser,
    &[""],
    "\
--arg\t--arg=ALPHA\t\tAlhpa argument
beta\tbeta\t\tbeta description\n\n",
  )
}

#[test]
fn positionals_with_no_completions_are_not_duplicated() -> Result<(), impl Debug> {
  let item_a = short('a').long("arg").help("Alhpa argument").argument::<String>("ALPHA");
  let item_b = positional::<String>("BETA").help("Beta argument");

  let parser = construct!(item_a, item_b).to_options();

  completes(
    &parser,
    &[""],
    "\
--arg\t--arg=ALPHA\t\tAlhpa argument
\tBETA\t\tBeta argument\n\n",
  )
}
