//! This example shows dynamic shell completion features

use std::io;
use std::io::Write as _;
use std::process::ExitCode;

use bpaf::Parser as _;
use bpaf::construct;
use bpaf::long;
use bpaf::short;

fn main() -> ExitCode {
  let avocado = short('a').long("avocado").help("Use avocado").switch();
  let banana = short('b').long("banana").help("Use banana").switch();
  let batman = long("bananananana").help("I'm Batman").switch();
  let calculator = long("calculator")
    .help("calculator expression")
    .argument::<String>("EXPR")
    .complete(|input| {
      ["alpha", "beta", "banana", "cat", "durian"]
        .into_iter()
        .filter(|name| name.starts_with(input))
        .map(|name| (name, None))
        .collect()
    });
  let parser = construct!(avocado, banana, batman, calculator)
    .to_options()
    .descr("Dynamic autocomplete example")
    .footer(
      "\
    bpaf supports dynamic autocompletion for a few shells, make sure your binary is in $PATH
     and try using one of those this output should go into a file that depends on your shell:
    $ csample --bpaf-complete-style-bash
    $ csample --bpaf-complete-style-zsh
    $ csample --bpaf-complete-style-fish
    $ csample --bpaf-complete-style-elvish",
    );

  parser
    .fallback_to_usage()
    .run_with(|(with_avocado, with_banana, with_batman, expr)| {
      writeln!(
        io::stdout(),
        "avocado: {with_avocado}, banana: {with_banana}, batman: {with_batman}, expression: {expr}"
      )
    })
}
