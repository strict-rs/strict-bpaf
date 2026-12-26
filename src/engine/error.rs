//! Unsuccessful parsing outcomes and messages about them.

use std::io;
use std::io::Write as _;
use std::ops::Range;
use std::process::ExitCode;

use super::arg::Arg;
use super::args::State;
use super::args::ValueSource;
use super::buffer::Doc;
use super::buffer::Style;
use super::color::Color;
use super::color::paint;
use super::doc::ColorChoice;
use super::item::Item;
use super::meta::Meta;
use super::meta_help::Metavar;
use super::meta_youmean::Suggestion;
use super::meta_youmean::Variant;
use super::meta_youmean::suggest;

/// Unsuccessful command line parsing outcome, internal representation
#[derive(Debug)]
pub struct Error(pub(super) Message);

impl Error {
  /// Combine errors of two parsers that both failed
  pub(super) fn combine_with(self, other: Self) -> Self {
    Self(self.0.combine_with(other.0))
  }

  /// Parser is missing a single item in the current scope
  pub(super) fn missing(args: &State, primitive: Item) -> Self {
    let scope = args.scope();
    Self(Message::Missing(vec![MissingItem {
      item: primitive,
      position: scope.start,
      scope,
    }]))
  }
}

/// What went wrong, internal representation
#[derive(Debug)]
pub(super) enum Message {
  // those can be caught ---------------------------------------------------------------
  /// Tried to consume an env variable with no fallback, variable was not set
  NoEnv(&'static str),

  /// User specified an error message on some
  ParseSome(&'static str),

  /// User asked for parser to fail explicitly
  ParseFail(&'static str),

  /// `pure_with` failed to parse a value
  PureFailed(String),

  /// Expected one of those values
  ///
  /// Used internally to generate better error messages
  Missing(Vec<MissingItem>),

  // those cannot be caught-------------------------------------------------------------
  /// Parsing failed and this is the final output
  ParseFailure(ParseFailure),

  /// Tried to consume a strict positional argument, value was present but was not strictly
  /// positional
  StrictPos(Metavar),

  /// Tried to consume a non-strict positional argument, but the value was strict
  NonStrictPos(Metavar),

  /// Parser provided by user failed to parse a value
  ParseFailed(Option<ValueSource>, String),

  /// Parser provided by user failed to validate a value
  GuardFailed(Option<usize>, &'static str),

  /// Argument requires a value but something else was passed,
  /// required: `--foo <BAR>`
  /// given: `--foo --bar`
  ///        `--foo -- bar`
  ///        `--foo`
  NoArgument(usize, Metavar),

  /// Parser is expected to consume all the things from the command line this item will contain an
  /// index of the unconsumed value
  Unconsumed(usize),

  /// argument is ambigoups - parser can accept it as both a set of flags and a short flag with no =
  Ambiguity(Ambiguity),

  /// Suggested fixes for typos or missing input
  Suggestion(usize, Suggestion),

  /// Two arguments are mutually exclusive
  /// --release --dev
  Conflict {
    /// Argument that was accepted
    winner: usize,
    /// Argument that can't be used along with it
    loser:  usize,
  },

  /// Expected one or more items in the scope, got someting else if any
  Expected(Vec<Item>, Option<usize>),

  /// Parameter is accepted but only once
  OnlyOnce(usize),
}

/// Word such as `-abc` that starts with a name of both a flag and an argument
#[derive(Debug, Clone, Eq, PartialEq)]
pub(super) struct Ambiguity {
  /// The first name
  pub(super) first:  char,
  /// The second name, if those are all flags
  pub(super) second: char,
  /// Everything after the first name
  pub(super) rest:   String,
}

/// Missing item in a context
#[derive(Debug, Clone)]
pub(super) struct MissingItem {
  /// Item that is missing
  item:     Item,
  /// Position it is missing from - exact for positionals, earliest possible for flags
  position: usize,
  /// Range where search was performed, important for combinators that narrow the search scope
  /// such as adjacent
  scope:    Range<usize>,
}

/// Unsuccessful command line parsing outcome, use it for unit tests
///
/// When [`OptionParser::run_inner`](crate::OptionParser::run_inner) produces `Err(ParseFailure)` it means that the parser couldn't
/// produce the value it supposed to produce and the program should terminate.
///
/// If you are handling variants manually - `Stdout` contains formatted output and you can use any
/// logging framework to produce the output, `Completion` should be printed to stdout unchanged -
/// shell completion mechanism relies on that. In both cases application should exit with error
/// code of 0. `Stderr` variant indicates a genuinly parsing error which should be printed to
/// stderr or a logging framework of your choice as an error and the app should exit with error
/// code of 1. [`ParseFailure::print_message`] performs printing and [`ParseFailure::exit_code`]
/// produces the exit code to use.
///
/// For purposes of for unit testing for user parsers, you can consume it with
/// [`ParseFailure::into_stdout`] and [`ParseFailure::into_stderr`] - both of which produce an
/// unformatted `String` that parser might produce if failure type is correct or give the failure
/// back otherwise.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ParseFailure {
  /// Print this to stdout and exit with success code
  Stdout(Doc, bool),
  /// This also goes to stdout with exit code of 0, this cannot be Doc because completion needs
  /// more control about rendering
  Completion(String),
  /// Print this to stderr and exit with failure code
  Stderr(Doc),
}

/// Output stream for a rendered parse failure.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MessageStream {
  /// Rendered message belongs on stdout.
  Stdout,
  /// Rendered message belongs on stderr.
  Stderr,
}

/// Fully rendered parse-failure output.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RenderedParseFailure {
  /// Stream the message should be written to.
  pub stream:    MessageStream,
  /// Rendered text, including any trailing newline `bpaf` would print.
  pub text:      String,
  /// Process exit code associated with the parse outcome.
  pub exit_code: i32,
}

impl ParseFailure {
  /// Returns the contained `stderr` values - for unit tests
  ///
  /// # Errors
  ///
  /// Gives the failure back if it goes to `stdout`
  pub fn into_stderr(self) -> Result<String, Self> {
    match self {
      Self::Stderr(doc) => Ok(doc.monochrome(true)),
      Self::Completion(_) | Self::Stdout(..) => Err(self),
    }
  }

  /// Returns the contained `stdout` values - for unit tests
  ///
  /// # Errors
  ///
  /// Gives the failure back if it goes to `stderr`
  pub fn into_stdout(self) -> Result<String, Self> {
    match self {
      Self::Stdout(doc, full) => Ok(doc.monochrome(full)),
      Self::Completion(completion) => Ok(completion),
      Self::Stderr(_) => Err(self),
    }
  }

  /// Returns the exit code for the failure
  #[must_use]
  pub fn exit_code(self) -> i32 {
    match self {
      Self::Stdout(..) | Self::Completion(_) => 0,
      Self::Stderr(_) => 1,
    }
  }

  /// Prints a message to `stdout` or `stderr` appropriate to the failure.
  ///
  /// # Errors
  ///
  /// Fails when the stream doesn't accept the whole message, for example if it goes to a pipe
  /// that is already closed.
  pub fn print_message(&self, max_width: usize) -> io::Result<()> {
    let rendered = self.render_message(ColorChoice::Auto, max_width);
    match rendered.stream {
      MessageStream::Stdout => {
        let mut stdout = io::stdout().lock();
        stdout.write_all(rendered.text.as_bytes())?;
        stdout.flush()
      }
      MessageStream::Stderr => io::stderr().lock().write_all(rendered.text.as_bytes()),
    }
  }

  /// Render a message to `stdout` or `stderr` appropriate to the failure.
  #[must_use]
  pub fn render_message(&self, color: ColorChoice, max_width: usize) -> RenderedParseFailure {
    let colors = Color::from(color);
    match *self {
      Self::Stdout(ref doc, full) => RenderedParseFailure {
        stream:    MessageStream::Stdout,
        text:      [&doc.render_console(full, colors, max_width), "\n"].concat(),
        exit_code: 0,
      },
      Self::Completion(ref completion) => RenderedParseFailure {
        stream:    MessageStream::Stdout,
        text:      completion.clone(),
        exit_code: 0,
      },
      Self::Stderr(ref doc) => RenderedParseFailure {
        stream:    MessageStream::Stderr,
        text:      [
          &paint(colors, Style::Invalid, "Error: "),
          doc.render_console(true, colors, max_width).as_str(),
          "\n",
        ]
        .concat(),
        exit_code: 1,
      },
    }
  }
}

/// Parsing stopped and the user already knows why
///
/// Produced by [`OptionParser::run`](crate::OptionParser::run) after printing a help message, completion, or a parsing error.
/// Return [`exit_code`](RunFailure::exit_code) from `main` to finish the program. [`run_with`](crate::OptionParser::run_with) does that for you.
#[derive(Debug, thiserror::Error)]
#[error("parser stopped the program with a message for the user")]
pub struct RunFailure {
  /// What was printed
  pub failure: ParseFailure,
  /// Outcome of printing it
  pub written: io::Result<()>,
}

impl RunFailure {
  /// Exit code for the program
  ///
  /// Success for help messages and completion, failure for parsing errors or if user can't see the
  /// message because writing it failed.
  pub const fn exit_code(&self) -> ExitCode {
    match (&self.failure, &self.written) {
      (&(ParseFailure::Stdout(..) | ParseFailure::Completion(_)), &Ok(())) => ExitCode::SUCCESS,
      (&ParseFailure::Stderr(_), _) | (_, &Err(_)) => ExitCode::FAILURE,
    }
  }
}

impl From<RunFailure> for ExitCode {
  fn from(failure: RunFailure) -> Self {
    failure.exit_code()
  }
}

/// Parser breaks a restriction `bpaf` relies on
///
/// Produced by [`OptionParser::check_invariants`](crate::OptionParser::check_invariants)
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
#[error(
  "bpaf usage BUG: all positional and command items must be placed in the right most position of the structure or tuple they are in but \
   {misplaced} breaks this rule. See bpaf documentation for `positional` for details."
)]
pub struct InvariantViolation {
  /// Named item that follows a positional item or a command, as it looks in a usage line
  pub misplaced: Doc,
}

impl InvariantViolation {
  /// Make sure positional items and commands go after everything else
  pub(super) fn check(meta: &Meta) -> Result<(), Self> {
    let Some(primitive) = meta.misplaced_item() else {
      return Ok(());
    };
    let mut misplaced = Doc::default();
    misplaced.write_item(primitive);
    Err(Self {
      misplaced,
    })
  }
}

impl From<InvariantViolation> for ParseFailure {
  fn from(violation: InvariantViolation) -> Self {
    Self::Stderr(Doc::from(violation.to_string().as_str()))
  }
}

/// Text of an argument, names are not included
fn textual_part(args: &State, ix: Option<usize>) -> Option<String> {
  match *args.items.get(ix?)? {
    Arg::Short(..) | Arg::Long(..) => None,
    Arg::Value(ref text) | Arg::Word(ref text) | Arg::PosWord(ref text) => Some(text.to_string_lossy().into_owned()),
  }
}

/// Show an empty option value with the spelling that supplied it.
/// A positional word can follow a switch without belonging to it.
#[allow(
  clippy::single_call_fn,
  reason = "conversion diagnostics preserve the distinction between empty positional, separate, and attached values"
)]
fn failed_value(args: &State, source: &ValueSource) -> Option<String> {
  let (index, named) = match *source {
    ValueSource::Item(index) => (index, false),
    ValueSource::Named(index) => (index, true),
    ValueSource::Environment(name) => return Some(name.to_owned()),
  };
  let word = textual_part(args, Some(index))?;
  if !word.is_empty() {
    return Some(word);
  }
  if named
    && let Some(option @ &(Arg::Short(_, attached, _) | Arg::Long(_, attached, _))) =
      index.checked_sub(1).and_then(|key| args.items.get(key))
  {
    let separator = if attached { "=" } else { " " };
    return Some(format!("{option}{separator}\"\""));
  }
  Some("\"\"".to_owned())
}

/// Was the same name used earlier?
#[allow(
  clippy::single_call_fn,
  reason = "looking for an earlier use of the same name fails early with `?` when there's nothing to compare"
)]
fn is_repeated(args: &State, ix: usize) -> Option<bool> {
  let current = args.items.get(ix)?;
  Some(args.items.iter().take(ix).any(|earlier| earlier.same_name(current)))
}

/// Write a reference to an argument from the command line
fn write_arg(doc: &mut Doc, args: &State, ix: usize, style: Style) {
  doc.term(|term| {
    if let Some(arg) = args.items.get(ix) {
      term.write_str(&arg.to_string(), style);
    }
  });
}

/// Write suggested fix for an argument
#[allow(
  clippy::single_call_fn,
  reason = "suggestions are a family of messages with their own variants, separate from what the parser itself reports"
)]
fn write_suggestion(doc: &mut Doc, args: &State, ix: usize, suggestion: &Suggestion) {
  match *suggestion {
    Suggestion::Variant(variant) => {
      let text = args.items.get(ix).map_or_default(ToString::to_string);
      let ty = match args.items.get(ix) {
        _ if text.starts_with('-') => "flag",
        Some(&Arg::Value(_)) => "argument value",
        _ => "command or positional",
      };
      doc.text(&format!("no such {ty}: "));
      write_arg(doc, args, ix, Style::Invalid);
      doc.text(", did you mean ");
      doc.term(|term| match variant {
        Variant::CommandLong(name) => term.literal(name),
        Variant::Flag(name) => term.literal(&name.to_string()),
      });
    }
    Suggestion::MissingDash(name) => {
      doc.text("no such flag: ");
      doc.term(|term| term.literal(&format!("-{name}")));
      doc.text(" (with one dash), did you mean ");
      doc.term(|term| term.literal(&format!("--{name}")));
    }
    Suggestion::ExtraDash(name) => {
      doc.text("no such flag: ");
      doc.term(|term| term.literal(&format!("--{name}")));
      doc.text(" (with two dashes), did you mean ");
      doc.term(|term| term.literal(&format!("-{name}")));
    }
    Suggestion::Nested(command, variant) => {
      doc.text(match variant {
        Variant::CommandLong(_) => "subcommand ",
        Variant::Flag(_) => "flag ",
      });
      write_arg(doc, args, ix, Style::Literal);
      doc.text(" is not valid in this context, did you mean to pass it to command ");
      doc.term(|term| term.literal(command));
    }
  }
  doc.text("?");
}

/// Write what parser needs
#[allow(
  clippy::single_call_fn,
  reason = "the list of expected items is cut off at two, which is a wording rule independent from what was found instead"
)]
fn write_expected(doc: &mut Doc, expected: &[Item]) {
  doc.text("expected ");
  match *expected {
    [] => doc.text("no arguments"),
    [ref single] => doc.term(|term| term.write_item(single)),
    [ref first, ref second] => {
      doc.term(|term| term.write_item(first));
      doc.text(" or ");
      doc.term(|term| term.write_item(second));
    }
    [ref first, ref second, ..] => {
      doc.term(|term| term.write_item(first));
      doc.text(", ");
      doc.term(|term| term.write_item(second));
      doc.text(", or more");
    }
  }
}

/// Write why an argument has no value: `--foo requires an argument FOO, got a flag --bar, try
/// --foo=--bar to use it as an argument` or just the first part
#[allow(
  clippy::single_call_fn,
  reason = "this message depends on the argument after the one it is about and can suggest how to combine them"
)]
fn write_no_argument(doc: &mut Doc, args: &State, ix: usize, metavar: Metavar) {
  write_arg(doc, args, ix, Style::Literal);
  doc.text(" requires an argument ");
  doc.term(|term| term.metavar(metavar));
  if let Some(&(Arg::Short(_, _, ref flag) | Arg::Long(_, _, ref flag))) = args.get(ix.saturating_add(1)) {
    let text = flag.to_string_lossy();
    doc.text(", got a flag ");
    doc.term(|term| term.invalid(&text));
    doc.text(", try ");
    doc.term(|term| {
      let name = args.items.get(ix).map_or_default(ToString::to_string);
      term.literal(&format!("{name}={text}"));
    });
    doc.text(" to use it as an argument");
  }
}

/// Write two ways to resolve an ambiguity
#[allow(
  clippy::single_call_fn,
  reason = "both suggested spellings are built from the same parts of a word and need to stay consistent with each other"
)]
fn write_ambiguity(doc: &mut Doc, args: &State, ambiguity: &Ambiguity) {
  let Ambiguity {
    first,
    second,
    ref rest,
  } = *ambiguity;
  if let Some(name) = args.path.first() {
    doc.literal(name);
    doc.text(" supports ");
  } else {
    doc.text("app supports ");
  }
  doc.term(|term| term.literal(&format!("-{first}")));
  doc.text(" as both an option and an option-argument, try to split ");
  doc.term(|term| term.literal(&format!("-{first}{rest}")));
  doc.text(" into individual options (");
  doc.literal(&format!("-{first} -{second} .."));
  doc.text(") or use ");
  doc.term(|term| term.literal(&format!("-{first}={rest}")));
  doc.text(" syntax to disambiguate");
}

impl Message {
  /// Can `optional` and fallbacks ignore this?
  pub(super) const fn can_catch(&self) -> bool {
    match *self {
      Self::NoEnv(_) | Self::ParseSome(_) | Self::ParseFail(_) | Self::Missing(_) | Self::PureFailed(_) | Self::NonStrictPos(_) => true,
      Self::StrictPos(_)
      | Self::ParseFailed(..)
      | Self::GuardFailed(..)
      | Self::Unconsumed(_)
      | Self::Ambiguity(_)
      | Self::Suggestion(..)
      | Self::Conflict {
        ..
      }
      | Self::ParseFailure(_)
      | Self::Expected(..)
      | Self::OnlyOnce(_)
      | Self::NoArgument(..) => false,
    }
  }

  /// A list of errors that `catch` can't catch
  pub(super) const fn wrong_input(&self) -> bool {
    matches!(
      *self,
      Self::StrictPos(_) | Self::NonStrictPos(_) | Self::NoArgument(..) | Self::Unconsumed(_) | Self::Ambiguity(_)
    )
  }

  /// Pick the most useful message or combine both
  fn combine_with(self, other: Self) -> Self {
    match (self, other) {
      // combine missing elements
      (Self::Missing(mut missing), Self::Missing(more)) => {
        missing.extend(more);
        Self::Missing(missing)
      }
      // help output takes priority, otherwise earliest wins
      (this, that) => {
        let this_is_final = matches!(this, Self::ParseFailure(_));
        if !this_is_final && (matches!(that, Self::ParseFailure(_)) || this.can_catch()) {
          that
        } else {
          this
        }
      }
    }
  }

  /// Turn the message into text, look for a better explanation if there can be one
  pub(super) fn render(self, args: &State, meta: &Meta) -> ParseFailure {
    let mut doc = Doc::default();
    match self {
      // already rendered
      Self::ParseFailure(failure) => return failure,
      Self::Missing(missing) => return summarize_missing(&missing, meta, args).render(args, meta),

      // Error: --foo is not expected in this context
      Self::Unconsumed(ix) => {
        if let Some(better) = explain_unconsumed(args, ix, meta) {
          return better.render(args, meta);
        }
        write_arg(&mut doc, args, ix, Style::Invalid);
        doc.text(" is not expected in this context");
      }

      // Error: environment variable FOO is not set
      Self::NoEnv(name) => {
        doc.text("environment variable ");
        doc.term(|term| term.invalid(name));
        doc.text(" is not set");
      }

      // Error: FOO expected to be on the right side of --
      Self::StrictPos(metavar) => {
        doc.text("expected ");
        doc.term(|term| term.metavar(metavar));
        doc.text(" to be on the right side of ");
        doc.term(|term| term.literal("--"));
      }

      // Error: FOO expected to be on the left side of --
      Self::NonStrictPos(metavar) => {
        doc.text("expected ");
        doc.term(|term| term.metavar(metavar));
        doc.text(" to be on the left side of ");
        doc.term(|term| term.literal("--"));
      }

      // Error: <message from some or fail>
      Self::ParseSome(message) | Self::ParseFail(message) => doc.text(message),

      // Error: couldn't parse FIELD: <FromStr message>
      Self::ParseFailed(source, message) => {
        doc.text("couldn't parse");
        if let Some(ValueSource::Environment(_)) = source {
          doc.text(" the value of environment variable");
        }
        if let Some(field) = source.as_ref().and_then(|origin| failed_value(args, origin)) {
          doc.text(" ");
          doc.term(|term| term.invalid(&field));
        }
        doc.text(": ");
        doc.text(&message);
      }

      // Error: ( FIELD:  | check failed: ) <message from guard>
      Self::GuardFailed(ix, message) => {
        if let Some(field) = textual_part(args, ix) {
          doc.term(|term| term.invalid(&field));
          doc.text(": ");
        } else {
          doc.text("check failed: ");
        }
        doc.text(message);
      }

      Self::NoArgument(ix, metavar) => write_no_argument(&mut doc, args, ix, metavar),

      // Error: <message from pure_with>
      Self::PureFailed(message) => doc.text(&message),

      // Error: app supports -f as both an option and an option-argument, try to split -foo
      // into invididual options (-f -o ..) or use -f=oo syntax to disambiguate
      Self::Ambiguity(ambiguity) => write_ambiguity(&mut doc, args, &ambiguity),

      // Error: No such (flag|argument|command), did you mean  ...
      Self::Suggestion(ix, suggestion) => write_suggestion(&mut doc, args, ix, &suggestion),

      // Error: Expected (no arguments|--foo), got ..., pass --help
      Self::Expected(expected, actual) => {
        write_expected(&mut doc, &expected);
        if let Some(ix) = actual {
          doc.text(", got ");
          write_arg(&mut doc, args, ix, Style::Invalid);
          doc.text(". Pass ");
        } else {
          doc.text(", pass ");
        }
        doc.term(|term| term.literal("--help"));
        doc.text(" for usage information");
      }

      // Error: --intel cannot be used at the same time as --att
      Self::Conflict {
        winner,
        loser,
      } => {
        write_arg(&mut doc, args, loser, Style::Literal);
        doc.text(" cannot be used at the same time as ");
        write_arg(&mut doc, args, winner, Style::Literal);
      }

      // Error: argument FOO cannot be used multiple times in this context
      Self::OnlyOnce(ix) => {
        doc.text("argument ");
        write_arg(&mut doc, args, ix, Style::Literal);
        doc.text(" cannot be used multiple times in this context");
      }
    }
    ParseFailure::Stderr(doc)
  }
}

/// Look for a reason behind an argument nobody consumed
#[allow(
  clippy::single_call_fn,
  reason = "the order of explanations from the most specific one down is a priority list of its own"
)]
fn explain_unconsumed(args: &State, ix: usize, meta: &Meta) -> Option<Message> {
  if let Some((loser, winner)) = args.conflict() {
    return Some(Message::Conflict {
      winner,
      loser,
    });
  }
  if is_repeated(args, ix)? {
    return Some(Message::OnlyOnce(ix));
  }
  let (typo, suggestion) = suggest(args, meta)?;
  Some(Message::Suggestion(typo, suggestion))
}

/// go over all the missing items, pick the left most scope
#[allow(
  clippy::single_call_fn,
  reason = "choosing a scope and what to expect inside of it has to finish before any of it can be rendered"
)]
fn summarize_missing(missing: &[MissingItem], meta: &Meta, args: &State) -> Message {
  // missing items can belong to different scopes, pick the best scope to work with
  let Some(best) = missing
    .iter()
    .max_by_key(|candidate| (candidate.position, candidate.scope.start))
  else {
    return Message::ParseSome("parser requires an extra flag, argument or parameter, but its name is hidden by the author");
  };

  let mut saw_command = false;
  let mut expected = Vec::new();
  for candidate in missing.iter().filter(|candidate| candidate.scope == best.scope) {
    let is_command = matches!(candidate.item, Item::Command { .. });
    if !(saw_command && is_command) {
      expected.push(candidate.item.clone());
    }
    saw_command |= is_command;
  }

  let mut scoped = args.clone();
  scoped.set_scope(best.scope.start.max(best.position)..best.scope.end);
  let actual = scoped.items_iter().next().map(|(ix, _)| ix);
  if actual.is_some()
    && let Some((typo, suggestion)) = suggest(&scoped, meta)
  {
    return Message::Suggestion(typo, suggestion);
  }
  Message::Expected(expected, actual)
}
