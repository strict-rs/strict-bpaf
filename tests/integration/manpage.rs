//! Manual pages.

use std::path::Path;

use bpaf::OptionParser;
use bpaf::Parser as _;
use bpaf::construct;
use bpaf::doc::Section;
use bpaf::long;
use bpaf::positional;
use bpaf::short;
use strict_test_support::TestFailure;
use strict_test_support::ensure_snapshot;

/// Render a manual page and compare it to a snapshot
fn ensure_manpage<T>(parser: &OptionParser<T>, snapshot: &str) -> Result<(), TestFailure> {
  let authors = Some(env!("CARGO_PKG_AUTHORS"));
  let roff = parser.render_manpage("simple", &Section::General, Some("Aug 2022"), authors, Some("asdf"));
  ensure_snapshot(&roff, Path::new(snapshot), "manual page matches its snapshot")
}

/// Parser with the single command `name`, which runs `inner` and shows `description`
fn only_command<T: 'static>(name: &'static str, description: &str, inner: OptionParser<T>) -> OptionParser<T> {
  inner.descr(description).command(name).to_options()
}

#[test]
fn simple() -> Result<(), TestFailure> {
  let kraken = short('d').long("kraken").help("Unleash the kraken").switch();

  let user = long("user").env("USER").help("Log in as this user").argument::<String>("USER");

  let options = construct!(kraken, user)
    .to_options()
    .descr("I am a program and I do things")
    .header("Sometimes they even work.")
    .footer("Beware `-d`, dragons be here");

  ensure_manpage(&options, "tests/snapshots/manpage_simple.snap")
}

#[test]
fn nested() -> Result<(), TestFailure> {
  let cmd = short('d')
    .help("dragon")
    .argument::<String>("y")
    .to_options()
    .descr("I am a program and I do things")
    .header("Sometimes they even work. 1")
    .footer("Beware `-d`, dragons be here 1")
    .command("cmd");

  let dmc = short('k')
    .help("kraken")
    .argument("x")
    .to_options()
    .descr("I am a program and I do things 2")
    .header("Sometimes they even work. 2")
    .footer("Beware `-d`, dragons be here 2")
    .command("dmc")
    .short('d');

  let file = positional::<String>("C").help("Mystery file");

  let mystery = short('d').long("ddd").help("mystery arg").argument::<String>("D");

  let commands = construct!([cmd, dmc]);

  let options = construct!(mystery, file, commands)
    .to_options()
    .descr("I am a program and I do things 3")
    .header("Sometimes they even work. 3")
    .footer("Beware `-d`, dragons be here 3");

  ensure_manpage(&options, "tests/snapshots/manpage_nested.snap")
}

#[test]
fn very_nested() -> Result<(), TestFailure> {
  let kraken = short('k').help("Unleash the Kraken").argument::<String>("NAME");
  let lvl4 = only_command("lvl4", "lvl 4 description", kraken.to_options());
  let lvl3 = only_command("lvl3", "lvl 3 description", lvl4);
  let lvl2 = only_command("lvl2", "lvl 2 description", lvl3);
  let lvl1 = only_command("lvl1", "lvl 1 description", lvl2);

  ensure_manpage(&lvl1, "tests/snapshots/manpage_very_nested.snap")
}
