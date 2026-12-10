//! Markdown documentation.

use std::fmt::Debug;
use std::path::Path;

use bpaf::Bpaf;
use bpaf::OptionParser;
use bpaf::Parser as _;
use bpaf::construct;
use bpaf::long;
use bpaf::positional;
use bpaf::short;
use strict_test_support::ComparisonFailure;
use strict_test_support::TestFailure;
use strict_test_support::ensure_eq;
use strict_test_support::ensure_snapshot;

use super::Message;
use super::Outcome;
use super::with_switch;

#[test]
fn simple() -> Result<(), TestFailure> {
  let kraken = short('d').long("kraken").help("Unleash the kraken").switch();

  let user = long("user").env("USER").help("Log in as this user").argument::<String>("USER");

  let item_a = short('a').req_flag(());
  let item_b = positional::<usize>("B");
  let oddpos = construct!(item_a, item_b).adjacent();

  let options = construct!(kraken, user, oddpos)
    .to_options()
    .descr("I am a program and I do things")
    .header("Sometimes they even work.")
    .footer("Beware `-d`, dragons be here");
  let roff = options.render_markdown("simple");

  ensure_snapshot(
    &roff,
    Path::new("tests/snapshots/markdown_simple.snap"),
    "markdown matches its snapshot",
  )
}

#[test]
fn nested() -> Result<(), impl Debug> {
  #[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
  /// Options
  #[bpaf(options)]
  enum Options {
    #[bpaf(command)]
    /// Alpha
    Alpha,

    #[bpaf(command)]
    /// Beta
    ///
    /// More Beta
    ///
    /// Even More Beta
    Beta,
  }

  let expected = "


# Command summary

  * [`options`\u{21b4}](#options)
  * [`options alpha`\u{21b4}](#options-alpha)
  * [`options beta`\u{21b4}](#options-beta)

## options

Options

**Usage**: **`options`** _`COMMAND ...`_

**Available options:**
- **`-h`**, **`--help`** &mdash; \n  Prints help information



**Available commands:**
- **`alpha`** &mdash; \n  Alpha
- **`beta`** &mdash; \n  Beta


## options alpha

Alpha

**Usage**: **`options`** **`alpha`** \n
**Available options:**
- **`-h`**, **`--help`** &mdash; \n  Prints help information


## options beta

Beta

More Beta

Even More Beta

**Usage**: **`options`** **`beta`** \n
**Available options:**\n- **`-h`**, **`--help`** &mdash; \n  Prints help information


";
  ensure_eq(
    options().render_markdown("options"),
    expected.to_owned(),
    "markdown describes the parser",
  )
  .map(drop)
}

#[test]
fn multi_line_help() -> Result<(), impl Debug> {
  let opts = short('a').help("help\n\nmore help").switch().to_options();
  let expected = "\
# ml

**Usage**: **`ml`** \\[**`-a`**\\]

**Available options:**
- **`-a`** &mdash; \n  help

  more help
- **`-h`**, **`--help`** &mdash; \n  Prints help information


";
  ensure_eq(opts.render_markdown("ml"), expected.to_owned(), "markdown describes the parser").map(drop)
}

#[test]
fn no_help() -> Result<(), impl Debug> {
  let opts = with_switch(short('a').help("help").switch(), 'b');

  let expected = "\
# ml

**Usage**: **`ml`** \\[**`-a`**\\] \\[**`-b`**\\]

**Available options:**
- **`-a`** &mdash; \n  help
- **`-b`**\n- **`-h`**, **`--help`** &mdash; \n  Prints help information\n\n\n";
  ensure_eq(opts.render_markdown("ml"), expected.to_owned(), "markdown describes the parser").map(drop)
}

#[test]
fn codeblock_space_help() -> Result<(), impl Debug> {
  #[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
  #[bpaf(options)]
  struct Options {
    /// Verbose help
    ///
    ///     block
    ///     of
    ///     code
    verbose: bool,
  }

  shows_code(
    &options(),
    "\
Usage: [--verbose]

Available options:
        --verbose  Verbose help
                   block
                   of
                   code
    -h, --help     Prints help information
",
    "\
# ml

**Usage**: **`ml`** \\[**`--verbose`**\\]

**Available options:**
- **`    --verbose`** &mdash; \n  Verbose help

  \n
  ```text
  block
  of
  code
  ```

- **`-h`**, **`--help`** &mdash; \n  Prints help information\n\n\n",
  )
}

#[test]
fn codeblock_ticks_help() -> Result<(), impl Debug> {
  #[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
  #[bpaf(options)]
  struct Options {
    /// Verbose help
    ///
    /// ```text
    /// block
    ///     of
    ///     code
    /// ```
    verbose: bool,
  }

  shows_code(
    &options(),
    "\
Usage: [--verbose]

Available options:
        --verbose  Verbose help
                   ```text
                   block
                       of
                       code
                   ```
    -h, --help     Prints help information
",
    "\
# ml

**Usage**: **`ml`** \\[**`--verbose`**\\]

**Available options:**
- **`    --verbose`** &mdash; \n  Verbose help

  \n  ```text
  block
      of
      code
  ```

- **`-h`**, **`--help`** &mdash; \n  Prints help information\n\n\n",
  )
}

/// Pair of the detailed help and the markdown that a parser shows
type Shown<T> = (Outcome<T>, String);

/// Difference between what a parser shows and what a test expects
type Mismatch<T> = Box<ComparisonFailure<Shown<T>, Shown<T>>>;

/// Require the code block in the help of `parser` to look like this in the detailed help and in its
/// markdown
fn shows_code<T: PartialEq>(parser: &OptionParser<T>, help: &str, markdown: &str) -> Result<(), Mismatch<T>> {
  let detailed = parser.run_inner(&["-hh"]).map_err(Message::from);
  let expected = (Err(Message::Stdout(help.to_owned())), markdown.to_owned());
  ensure_eq((detailed, parser.render_markdown("ml")), expected, "code looks the same everywhere")
    .map(drop)
    .map_err(Box::new)
}
