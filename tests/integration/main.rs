//! Behavior of parsers as seen through the public API.

use bpaf::Args;
use bpaf::OptionParser;
use bpaf::ParseFailure;
use bpaf::Parser;
use bpaf::construct;
use bpaf::positional;
use bpaf::short;
use strict_standard::ProcessRequest;
use strict_test_support::CapturedBinary;
use strict_test_support::ComparisonFailure;
use strict_test_support::PredicateFailure;
use strict_test_support::TestFailure;
use strict_test_support::capture_ignored_test_with;
use strict_test_support::ensure_eq;
use strict_test_support::ensure_that;

#[cfg(test)]
mod adjacent;
#[cfg(test)]
mod anywhere;
#[cfg(test)]
mod batteries;
#[cfg(test)]
mod chezmoi;
#[cfg(test)]
mod completion;
#[cfg(test)]
mod derive;
#[cfg(test)]
mod derive_behavior;
#[cfg(test)]
mod environment;
#[cfg(test)]
mod errors;
#[cfg(test)]
mod help_format;
#[cfg(test)]
mod invariant_checker;
#[cfg(test)]
mod manpage;
#[cfg(test)]
mod markdown;
#[cfg(test)]
mod meta_usage;
#[cfg(test)]
mod meta_youmean;
#[cfg(test)]
mod outcomes;
#[cfg(test)]
mod params;
#[cfg(test)]
mod polymorph;
#[cfg(test)]
mod positionals;
#[cfg(test)]
mod pure_with;
#[cfg(test)]
mod tests;

/// Text a parser shows instead of producing a value
#[derive(Debug, Eq, PartialEq)]
enum Message {
  /// Help or version, program succeeds.
  Stdout(String),
  /// Parsing error, program fails.
  Stderr(String),
  /// Input for the shell, program succeeds.
  Completion(String),
}

impl From<ParseFailure> for Message {
  fn from(failure: ParseFailure) -> Self {
    match failure {
      ParseFailure::Stdout(doc, full) => Self::Stdout(doc.monochrome(full)),
      ParseFailure::Stderr(doc) => Self::Stderr(doc.monochrome(true)),
      ParseFailure::Completion(text) => Self::Completion(text),
    }
  }
}

/// Everything a parser can produce
type Outcome<T> = Result<T, Message>;

/// Result of comparing the actual outcome to the expected one, a failure keeps both
///
/// Tests return it as `Result<(), impl Debug>`, this way values can have a type local to the test.
type Checked<T> = Result<(), Box<ComparisonFailure<Outcome<T>, Outcome<T>>>>;

/// Run a parser and require this outcome
fn check<'a, T: PartialEq>(parser: &OptionParser<T>, args: impl Into<Args<'a>>, expected: Outcome<T>) -> Checked<T> {
  let outcome = parser.run_inner(args).map_err(Message::from);
  ensure_eq(outcome, expected, "parser produces the expected outcome")
    .map(drop)
    .map_err(Box::new)
}

/// Require arguments to be parsed into this value
fn parses<'a, T: PartialEq>(parser: &OptionParser<T>, args: impl Into<Args<'a>>, expected: T) -> Checked<T> {
  check(parser, args, Ok(expected))
}

/// Require a message for the user in response to `--help` or similar
fn stdout<'a, T: PartialEq>(parser: &OptionParser<T>, args: impl Into<Args<'a>>, expected: &str) -> Checked<T> {
  check(parser, args, Err(Message::Stdout(expected.to_owned())))
}

/// Require a parsing error
fn stderr<'a, T: PartialEq>(parser: &OptionParser<T>, args: impl Into<Args<'a>>, expected: &str) -> Checked<T> {
  check(parser, args, Err(Message::Stderr(expected.to_owned())))
}

/// Ask to complete the last argument and require this response
fn completes<'a, T: PartialEq>(parser: &OptionParser<T>, args: impl Into<Args<'a>>, expected: &str) -> Checked<T> {
  check(parser, args.into().set_comp(0), Err(Message::Completion(expected.to_owned())))
}

/// Why a test in a child process failed
#[derive(Debug, thiserror::Error)]
enum ChildFailure {
  /// The process did not start, or the test in it failed. The captured output is inside.
  #[error(transparent)]
  Process(#[from] TestFailure),
  /// The process ended without running the test.
  #[error(transparent)]
  NotRun(#[from] Box<PredicateFailure<CapturedBinary>>),
}

/// Run the ignored test `test_path` in a child process, `configure` prepares the process
///
/// The test harness succeeds when no test has this path, so the number of passed tests is checked
/// too.
fn run_child(test_path: &str, configure: impl FnOnce(&mut ProcessRequest)) -> Result<(), ChildFailure> {
  let captured = capture_ignored_test_with(test_path, configure)?.ensure_success("test in a child process passes")?;
  ensure_that(captured, "child process runs one test", |child| {
    String::from_utf8_lossy(&child.output.stdout).contains("test result: ok. 1 passed")
  })
  .map(drop)
  .map_err(|failure| Box::new(failure).into())
}

/// Parser for `-a X`, restricted with `adjacent`
fn adjacent_pair() -> impl Parser<((), usize)> {
  let flag = short('a').req_flag(());
  let number = positional::<usize>("X");
  construct!(flag, number).adjacent()
}

/// Parser for `first` followed by the switch `name`
fn with_switch<T: 'static>(first: impl Parser<T> + 'static, name: char) -> OptionParser<(T, bool)> {
  let switch = short(name).switch();
  construct!(first, switch).to_options()
}

/// Parser for the switch `name` followed by `last`
fn after_switch<T: 'static>(name: char, last: impl Parser<T> + 'static) -> OptionParser<(bool, T)> {
  let switch = short(name).switch();
  construct!(switch, last).to_options()
}
