//! # Batteries included - helpful parsers that use only public API
//!
//! `bpaf` comes with a few extra functions that use only public API in their implementation. You
//! might find them useful either for your code or as an inspiration source
//!
//! **To use anything in this module you need to enable `batteries` cargo feature.**
//!
//! Examples contain combinatoric usage, for derive usage you should create a parser function and
//! use `external` annotation.

use std::fmt::Debug;

use super::meta_help::render_help;
pub use super::parser::cargo_helper;
use crate::Cx;
use crate::OptionParser;
use crate::Parser;
use crate::parsers::Named;
use crate::short;

/// `--verbose` and `--quiet` flags with results encoded as number
///
/// Parameters specify the offset and minimal/maximal values. Parser accepts many `-v | --verbose`
/// and `-q | --quiet` to increase and decrease verbosity respectively
///
/// # Usage
///
/// ```rust
/// # use bpaf::*;
/// use bpaf::batteries::*;
/// fn verbose() -> impl Parser<usize> {
///   verbose_and_quiet_by_number(2, 0, 5).map(|v| v as usize)
/// }
/// ```
#[must_use]
#[allow(
  clippy::single_call_fn,
  reason = "verbosity as a number is useful on its own, choosing from a slice is a convenience on top"
)]
pub fn verbose_and_quiet_by_number(offset: isize, min: isize, max: isize) -> impl Parser<isize> {
  let steps = |count| isize::try_from(count).unwrap_or(isize::MAX);
  let verbose = short('v')
    .long("verbose")
    .help("Increase output verbosity, can be used several times")
    .req_flag(())
    .count()
    .map(steps);
  let quiet = short('q')
    .long("quiet")
    .help("Decrease output verbosity, can be used several times")
    .req_flag(())
    .count()
    .map(steps);

  construct!(verbose, quiet).map(move |(up, down)| up.saturating_sub(down).saturating_add(offset).min(max).max(min))
}

/// `--verbose` and `--quiet` flags with results choosen from a slice of values
///
/// Parameters specify an array of possible values and a default index
///
/// # Usage
/// ```rust
/// # use bpaf::*;
/// use bpaf::batteries::*;
///
/// #[derive(Debug, Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
/// enum Level {
///   Error,
///   Warning,
///   Info,
///   Debug,
///   Trace,
/// }
///
/// fn verbose() -> impl Parser<Level> {
///   use Level::*;
///   verbose_by_slice(2, [Error, Warning, Info, Debug, Trace])
/// }
/// # let parser = verbose().to_options();
/// # let res = parser.run_inner(&[]).unwrap();
/// # assert_eq!(Level::Info, res);
/// # let res = parser.run_inner(&["-q"]).unwrap();
/// # assert_eq!(Level::Warning, res);
/// # let res = parser.run_inner(&["-qqq"]).unwrap();
/// # assert_eq!(Level::Error, res);
/// # let res = parser.run_inner(&["-qqqq"]).unwrap();
/// # assert_eq!(Level::Error, res);
/// # let res = parser.run_inner(&["-vvvvq"]).unwrap();
/// # assert_eq!(Level::Trace, res);
/// ```
#[must_use]
pub fn verbose_by_slice<T: Copy + 'static, const N: usize>(offset: usize, items: [T; N]) -> impl Parser<T> {
  let default = isize::try_from(offset).unwrap_or(isize::MAX);
  let last = isize::try_from(N.saturating_sub(1)).unwrap_or(isize::MAX);
  verbose_and_quiet_by_number(default, 0, last).parse(move |level| {
    let selected = usize::try_from(level).ok().and_then(|ix| items.get(ix));
    selected.copied().ok_or("there are no verbosity levels to choose from")
  })
}

/// Pick last passed value between two different flags
///
/// Usually `bpaf` only allows to parse a single instance for every invocation unless you specify
/// [`many`](Parser::many) or [`some`](Parser::some). `toggle_flag` would consume multiple instances of two different flags and
/// returns last specified value.
///
/// This function relies on a fact that selection between two different parsers prefers left most
/// value. This helps to preserve relative order of parsrs. You can use similar approach to combine
/// multiple flags accounting for their relative order.
///
/// Parser returns `Optional<T>` value, you can add a fallback with [`map`](Parser::map) or turn missing value info
/// failure with a custom error message with [`parse`](Parser::parse).
///
/// # Example
/// ```console
/// $ app --banana --no-banana --banana --banana
/// Some(Banana)
/// $ app
/// None
/// ```
///
/// # Usage
/// ```rust
/// # use bpaf::*;
/// use bpaf::batteries::toggle_flag;
///
/// #[derive(Copy, Clone, Debug, PartialEq, Eq)]
/// enum Select {
///   Banana,
///   NoBanana,
/// }
///
/// fn pick() -> impl Parser<Option<Select>> {
///   toggle_flag(
///     long("banana"),
///     Select::Banana,
///     long("no-banana"),
///     Select::NoBanana,
///   )
/// }
/// ```
pub fn toggle_flag<T: Copy + 'static>(flag_a: Cx<Named>, val_a: T, flag_b: Cx<Named>, val_b: T) -> impl Parser<Option<T>> {
  let this = flag_a.req_flag(val_a);
  let that = flag_b.req_flag(val_b);
  construct!([this, that]).many().map(|mut selected| selected.pop())
}

/// Get usage for a parser
///
/// In some cases you might want to print usage if user gave no command line options, in this case
/// you should add an enum variant to a top level enum, make it hidden with `#[bpaf(hide)]`, make
/// it default for the top level parser with something like `#[bpaf(fallback(Arg::Help))]`.
///
/// When handling cases you can do something like this for `Help` variant:
///
/// ```ignore
///     ...
///     Arg::Help => {
///         println!("{}", get_usage(parser()));
///         ExitCode::SUCCESS
///     }
///     ...
/// ```
#[must_use]
pub fn get_usage<T>(parser: OptionParser<T>) -> String
where
  T: Debug,
{
  let OptionParser {
    inner,
    info: documentation,
  } = parser;
  render_help(&[], &documentation, &inner.meta(), true).map_or_else(|violation| violation.to_string(), |help| help.monochrome(false))
}
