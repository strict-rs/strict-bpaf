//! Structures that implement different methods on [`Parser`] trait

use std::cmp::Ordering;
use std::fmt;
use std::iter;
use std::marker::PhantomData;

use super::args::State;
use super::buffer::Doc;
use super::buffer::MetaInfo;
#[cfg(feature = "autocomplete")]
use super::complete_gen::Comp;
#[cfg(feature = "autocomplete")]
use super::complete_gen::Complete as Completions;
use super::cx::Cx;
use super::error::Error;
use super::error::Message;
use super::error::ParseFailure;
use super::meta::Meta;
use super::parser::Parser;

/// Parser that substitutes missing value with a function results but not parser failure, created
/// with [`fallback_with`](Parser::fallback_with).
#[doc(hidden)]
#[derive(Debug)]
pub struct FallbackWith<T, P, F, E> {
  /// Parser for the value
  pub(super) inner:     P,
  /// Function that makes a fallback
  pub(super) fallback:  F,
  /// Fallback the way it looks in a help message
  pub(super) value_str: String,
  /// Types of the function
  pub(super) ctx:       PhantomData<(T, E)>,
}

/// Run a parser, produce a different value if there's nothing to parse
fn eval_or<T, P>(inner: &P, args: &mut State, fallback: impl FnOnce() -> Result<T, Error>) -> Result<T, Error>
where
  P: Parser<T>,
{
  let mut attempt = args.clone();
  match inner.eval(&mut attempt) {
    Ok(parsed) => {
      *args = attempt;
      Ok(parsed)
    }
    Err(Error(message)) => {
      #[cfg(feature = "autocomplete")]
      args.swap_comps(&mut attempt);
      if message.can_catch() {
        fallback()
      } else {
        Err(Error(message))
      }
    }
  }
}

/// Optional meta with a fallback shown after it
fn fallback_meta(inner: Meta, fallback: &str) -> Meta {
  let optional = Meta::Optional(Box::new(inner));
  if fallback.is_empty() {
    optional
  } else {
    Meta::Suffix(Box::new(optional), Box::new(Doc::from(fallback)))
  }
}

impl<T, P, F, E> Parser<T> for FallbackWith<T, P, F, E>
where
  P: Parser<T>,
  F: Fn() -> Result<T, E>,
  E: ToString,
{
  fn eval(&self, args: &mut State) -> Result<T, Error> {
    eval_or(&self.inner, args, || {
      (self.fallback)().map_err(|error| Error(Message::PureFailed(error.to_string())))
    })
  }

  fn meta(&self) -> Meta {
    fallback_meta(self.inner.meta(), &self.value_str)
  }
}

/// Parser with attached message to several fields, created with [`group_help`](Parser::group_help).
#[doc(hidden)]
#[derive(Debug)]
pub struct GroupHelp<P> {
  /// Parser for those fields
  pub(super) inner:   P,
  /// Title of the group
  pub(super) message: Doc,
}

impl<T, P> Parser<T> for GroupHelp<P>
where
  P: Parser<T>,
{
  #[cfg(feature = "autocomplete")]
  fn eval(&self, args: &mut State) -> Result<T, Error> {
    let (outcome, added) = args.isolate_comps(|state| self.inner.eval(state));
    if let Some(comp) = args.comp_mut() {
      comp.extend_with_group(self.message.to_completion().as_deref(), added);
    }
    outcome
  }

  #[cfg(not(feature = "autocomplete"))]
  fn eval(&self, args: &mut State) -> Result<T, Error> {
    self.inner.eval(args)
  }

  fn meta(&self) -> Meta {
    Meta::Subsection(Box::new(self.inner.meta()), Box::new(self.message.clone()))
  }
}

/// Parser with attached message to several fields, created with [`with_group_help`](Parser::with_group_help).
#[doc(hidden)]
#[derive(Debug)]
pub struct WithGroupHelp<P, F> {
  /// Parser for those fields
  pub(super) inner: P,
  /// Function that makes a title for the group
  pub(super) title: F,
}

impl<T, P, F> Parser<T> for WithGroupHelp<P, F>
where
  P: Parser<T>,
  F: Fn(MetaInfo<'_>) -> Doc,
{
  fn eval(&self, args: &mut State) -> Result<T, Error> {
    self.inner.eval(args)
  }

  fn meta(&self) -> Meta {
    let meta = self.inner.meta();
    let title = (self.title)(MetaInfo(&meta));
    Meta::Subsection(Box::new(meta), Box::new(title))
  }
}

/// Apply inner parser several times and collect the results, created with [`many`](Parser::many), [`some`](Parser::some), [`collect`](Parser::collect),
/// [`take`](Parser::take), [`at_least`](Parser::at_least) or [`in_range`](Parser::in_range).
///
/// The inner parser must succeed between `at_least` and `at_most` times (inclusive); `error` is
/// the message used when fewer than `at_least` items are available. Implements [`catch`](Cx).
#[doc(hidden)]
#[derive(Debug)]
pub struct Many<P, C, T> {
  /// Parser for a single value
  pub(super) inner:    P,
  /// Message for a collection that is too small
  pub(super) error:    &'static str,
  /// Smallest size of the collection
  pub(super) at_least: u32,
  /// Largest size of the collection
  pub(super) at_most:  u32,
  /// Stop at the first value that fails to parse
  pub(super) catch:    bool,
  /// Types of the collection and the value
  pub(super) ctx:      PhantomData<(C, T)>,
}

impl<P, C, T> Many<P, C, T> {
  /// Collect any number of values between `at_least` and `at_most`
  pub(super) const fn bounded(inner: P, at_least: u32, at_most: u32, error: &'static str) -> Self {
    Self {
      inner,
      error,
      at_least,
      at_most,
      catch: false,
      ctx: PhantomData,
    }
  }
}

impl<P, C, T> Cx<Many<P, C, T>> {
  /// Handle parse failures
  ///
  /// Can be useful to decide to skip parsing of some items on a command line When parser
  /// succeeds - `catch` version would return a value as usual if it fails - `catch` would restore
  /// all the consumed values and return None.
  #[cfg_attr(not(doctest), doc = include_str!("../docs2/some_catch.md"))]
  #[must_use]
  pub const fn catch(mut self) -> Self {
    self.0.catch = true;
    self
  }
}

impl<T, C, P> Parser<C> for Many<P, C, T>
where
  P: Parser<T>,
  C: FromIterator<T>,
{
  fn eval(&self, args: &mut State) -> Result<C, Error> {
    let mut len = usize::MAX;
    let mut count = 0_u32;
    let collected = iter::from_fn(|| {
      if count >= self.at_most {
        return None;
      }
      let next = parse_option(&self.inner, &mut len, args, self.catch).transpose()?;
      count = count.saturating_add(u32::from(next.is_ok()));
      Some(next)
    })
    .collect::<Result<C, Error>>()?;

    if count >= self.at_least {
      Ok(collected)
    } else {
      Err(Error(Message::ParseSome(self.error)))
    }
  }

  fn meta(&self) -> Meta {
    let inner = Box::new(self.inner.meta());
    Meta::Many(Box::new(if self.at_least == 0 {
      Meta::Optional(inner)
    } else {
      Meta::Required(inner)
    }))
  }
}

/// Parser that returns results as usual but not shown in `--help` output, created with
/// [`Parser::hide`]
#[doc(hidden)]
#[derive(Debug)]
pub struct Hide<P> {
  /// Parser to hide
  pub(super) inner: P,
}

impl<T, P> Parser<T> for Hide<P>
where
  P: Parser<T>,
{
  fn eval(&self, args: &mut State) -> Result<T, Error> {
    #[cfg(feature = "autocomplete")]
    let (outcome, _hidden) = args.isolate_comps(|state| self.inner.eval(state));
    #[cfg(not(feature = "autocomplete"))]
    let outcome = self.inner.eval(args);
    if let Err(Error(Message::Missing(_))) = outcome {
      Err(Error(Message::Missing(Vec::new())))
    } else {
      outcome
    }
  }

  fn meta(&self) -> Meta {
    Meta::Skip
  }
}

/// Parser that hides inner parser from usage line
///
/// No other changes to the inner parser
#[doc(hidden)]
#[derive(Debug)]
pub struct Usage<P> {
  /// Parser to change
  pub(super) inner: P,
  /// What to show instead, nothing at all if it's empty
  pub(super) usage: Doc,
}

impl<T, P> Parser<T> for Usage<P>
where
  P: Parser<T>,
{
  fn eval(&self, args: &mut State) -> Result<T, Error> {
    self.inner.eval(args)
  }

  fn meta(&self) -> Meta {
    Meta::CustomUsage(Box::new(self.inner.meta()), Box::new(self.usage.clone()))
  }
}

/// Parser that tries to either of two parsers and uses one that succeeeds, created with
/// [`construct!`](crate::construct!).
#[doc(hidden)]
#[derive(Debug)]
pub struct Alt<T> {
  /// Parser that wins if both consume the same items
  pub(super) this: Box<dyn Parser<T>>,
  /// The other parser
  pub(super) that: Box<dyn Parser<T>>,
}

impl<T> Parser<T> for Alt<T> {
  fn eval(&self, args: &mut State) -> Result<T, Error> {
    // create forks for both branches
    // if they both fail - fallback to the original arguments
    // if they both succed - pick the one that consumes left, remember the second one
    // if one succeeds - pick that, forget the remaining one unless we are doing completion
    #[cfg(feature = "autocomplete")]
    let comps = args.comp_mut().map_or_default(Completions::take_comps);
    let mut forks = Forks {
      this: args.clone(),
      that: args.clone(),
      #[cfg(feature = "autocomplete")]
      comps,
    };

    // code that does a bunch of comparing logic is shared across all invocations of parsers rather
    // than being inlined into each one.
    match (self.this.eval(&mut forks.this), self.that.eval(&mut forks.that)) {
      (Ok(this), Ok(that)) => Ok(match forks.both_succeeded(args) {
        Side::This => this,
        Side::That => that,
      }),
      (Ok(this), Err(error)) => forks.one_succeeded(args, Side::This, error).map(|()| this),
      (Err(error), Ok(that)) => forks.one_succeeded(args, Side::That, error).map(|()| that),
      (Err(this), Err(that)) => Err(forks.both_failed(args, this, that)),
    }
  }

  fn meta(&self) -> Meta {
    self.this.meta().or(self.that.meta())
  }
}

/// One of two alternative parsers
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Side {
  /// The first one
  This,
  /// The second one
  That,
}

/// Parsing states after running both alternatives
#[derive(Debug)]
struct Forks {
  /// After the first alternative
  this:  State,
  /// After the second alternative
  that:  State,
  /// Completions collected before that, alternatives add their own
  #[cfg(feature = "autocomplete")]
  comps: Vec<Comp>,
}

impl Forks {
  /// if higher depth parser succeeds - it takes a priority
  fn deeper(&self) -> Option<Side> {
    match self.this.depth().cmp(&self.that.depth()) {
      Ordering::Less => Some(Side::That),
      Ordering::Equal => None,
      Ordering::Greater => Some(Side::This),
    }
  }

  /// Switch to one of the states
  /// completion from different depths should never mix
  fn adopt(self, side: Side, args: &mut State) {
    *args = match side {
      Side::This => self.this,
      Side::That => self.that,
    };
    #[cfg(feature = "autocomplete")]
    if let Some(comp) = args.comp_mut() {
      comp.extend_comps(self.comps);
    }
  }

  /// Switch to the winner, if there's one, and keep completions from both alternatives.
  ///
  /// `conflict` is a position of an item consumed only by the winner, when both succeed.
  fn settle(mut self, args: &mut State, winner: Option<Side>, conflict: Option<usize>) {
    #[cfg(feature = "autocomplete")]
    self.merge_comps();
    match winner {
      Some(Side::This) => {
        if let Some(ix) = conflict {
          self.this.save_conflicts(&self.that, ix);
        }
        *args = self.this;
      }
      Some(Side::That) => {
        if let Some(ix) = conflict {
          self.that.save_conflicts(&self.this, ix);
        }
        *args = self.that;
      }
      // keep the completions but don't touch args otherwise
      None => {}
    }
    #[cfg(feature = "autocomplete")]
    if let Some(comp) = args.comp_mut() {
      comp.extend_comps(self.comps);
    }
  }

  /// pick the one that consumes left
  fn both_succeeded(self, args: &mut State) -> Side {
    if let Some(side) = self.deeper() {
      self.adopt(side, args);
      return side;
    }
    let untouched = args.len() == self.this.len() && args.len() == self.that.len();
    let (this_wins, conflict) = if untouched {
      (true, None)
    } else {
      self.this.pick_winner(&self.that)
    };
    let winner = if this_wins { Side::This } else { Side::That };
    self.settle(args, Some(winner), conflict);
    winner
  }

  /// pick the successful one unless the other one is a better match
  fn one_succeeded(self, args: &mut State, winner: Side, error: Error) -> Result<(), Error> {
    if let Some(side) = self.deeper() {
      self.adopt(side, args);
      return if side == winner { Ok(()) } else { Err(error) };
    }
    let remaining = match winner {
      Side::This => self.this.len(),
      Side::That => self.that.len(),
    };
    // non consuming parsers should not take priority
    if remaining == args.len() && error.0.wrong_input() {
      self.settle(args, None, None);
      return Err(error);
    }
    self.settle(args, Some(winner), None);
    Ok(())
  }

  /// fallback to the original arguments
  fn both_failed(self, args: &mut State, this: Error, that: Error) -> Error {
    if let Some(side) = self.deeper() {
      self.adopt(side, args);
      return match side {
        Side::This => this,
        Side::That => that,
      };
    }
    self.settle(args, None, None);
    this.combine_with(that)
  }

  /// Collect completions from both alternatives
  #[cfg(feature = "autocomplete")]
  fn merge_comps(&mut self) {
    let significant = self.first_consumer();
    for (side, state) in [(Side::That, &mut self.this), (Side::This, &mut self.that)] {
      if let Some(comp) = state.comp_mut()
        && significant != Some(side)
      {
        self.comps.extend(comp.take_comps());
      }
    }
  }

  /// If neither parser consumed anything - both can produce valid completions, otherwise
  /// look for the first "significant" consume and keep that parser
  ///
  /// This is needed to preserve completion from a choice between a positional and a flag
  /// See <https://github.com/pacak/bpaf/issues/303> for more details
  #[cfg(feature = "autocomplete")]
  fn first_consumer(&self) -> Option<Side> {
    if self.this.len() == self.that.len() {
      return None;
    }
    let last = self.this.items.len().saturating_sub(1);
    for (ix, arg) in self.this.items.iter().enumerate() {
      // During completion process named and unnamed arguments behave
      // different - `-` and `--` are positional arguments, but we want to produce
      // named items too. An empty string is also a special type of item that
      // gets passed when user starts completion without passing any actual data.
      //
      // All other strings are either valid named items or valid positional items
      // those are hopefully follow the right logic for being parsed/not parsed
      let text = arg.os_str();
      if ix == last && (text.is_empty() || text == "-" || text == "--") {
        return None;
      }
      match (self.this.present(ix)?, self.that.present(ix)?) {
        (false, true) => return Some(Side::This),
        (true, false) => return Some(Side::That),
        (true, true) | (false, false) => {}
      }
    }
    None
  }
}

/// Parser that applies a failing function to the result of another parser
pub type ParsedCx<T, P, F, E, R> = Cx<Parsed<T, P, F, E, R>>;

/// Parser that transforms parsed value with a failing function, created with [`parse`](Parser::parse)
#[doc(hidden)]
#[derive(Debug)]
pub struct Parsed<T, P, F, E, R> {
  /// Parser for the original value
  pub(super) inner:    P,
  /// Function to apply
  pub(super) parse_fn: F,
  /// Types of the function
  pub(super) ctx:      PhantomData<(T, E, R)>,
}

impl<T, P, F, E, R> Parser<R> for Parsed<T, P, F, E, R>
where
  P: Parser<T>,
  F: Fn(T) -> Result<R, E>,
  E: ToString,
{
  fn eval(&self, args: &mut State) -> Result<R, Error> {
    let original = self.inner.eval(args)?;
    (self.parse_fn)(original).map_err(|error| Error(Message::ParseFailed(args.current, error.to_string())))
  }

  fn meta(&self) -> Meta {
    self.inner.meta()
  }
}

/// Parser that substitutes missing value but not parse failure, created with [`fallback`](Parser::fallback).
#[doc(hidden)]
#[derive(Debug)]
pub struct Fallback<P, T> {
  /// Parser for the value
  pub(super) inner:     P,
  /// Value to use if there's none
  pub(super) value:     T,
  /// Fallback the way it looks in a help message
  pub(super) value_str: String,
}

impl<P, T> Parser<T> for Fallback<P, T>
where
  P: Parser<T>,
  T: Clone,
{
  fn eval(&self, args: &mut State) -> Result<T, Error> {
    eval_or(&self.inner, args, || Ok(self.value.clone()))
  }

  fn meta(&self) -> Meta {
    fallback_meta(self.inner.meta(), &self.value_str)
  }
}

/// An implementation detail for [`format_fallback`](Cx), to allow for custom fallback formatting.
struct DisplayWith<'a, T, F>(&'a T, F);

impl<T, F: Fn(&T, &mut fmt::Formatter<'_>) -> fmt::Result> fmt::Display for DisplayWith<'_, T, F> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    (self.1)(self.0, f)
  }
}

/// Fallback the way it looks in a help message
fn describe_fallback<T>(fallback: &T, format: impl Fn(&T, &mut fmt::Formatter<'_>) -> fmt::Result) -> String {
  format!("[default: {}]", DisplayWith(fallback, format))
}

impl<P, T> Cx<Fallback<P, T>> {
  /// Show [`fallback`](Parser::fallback) value in `--help` using [`Display`](fmt::Display) representation
  #[cfg_attr(not(doctest), doc = include_str!("../docs2/dis_fallback.md"))]
  #[must_use]
  pub fn display_fallback(self) -> Self
  where
    T: fmt::Display,
  {
    self.format_fallback(fmt::Display::fmt)
  }

  /// Show [`fallback`](Parser::fallback) value in `--help` using [`Debug`](fmt::Debug) representation
  #[cfg_attr(not(doctest), doc = include_str!("../docs2/deb_fallback.md"))]
  #[must_use]
  pub fn debug_fallback(self) -> Self
  where
    T: fmt::Debug,
  {
    self.format_fallback(fmt::Debug::fmt)
  }

  /// Show [`fallback`](Parser::fallback) value in `--help` using the provided formatting function.
  #[cfg_attr(not(doctest), doc = include_str!("../docs2/format_fallback.md"))]
  #[must_use]
  pub fn format_fallback(mut self, format: impl Fn(&T, &mut fmt::Formatter<'_>) -> fmt::Result) -> Self {
    self.0.value_str = describe_fallback(&self.0.value, format);
    self
  }
}

impl<P, T, F, E> Cx<FallbackWith<T, P, F, E>>
where
  F: Fn() -> Result<T, E>,
{
  /// Show [`fallback_with`](Parser::fallback_with) value in `--help` using [`Display`](fmt::Display) representation
  ///
  /// If fallback function fails - no value will show up
  #[cfg_attr(not(doctest), doc = include_str!("../docs2/dis_fallback_with.md"))]
  #[must_use]
  pub fn display_fallback(self) -> Self
  where
    T: fmt::Display,
  {
    self.format_fallback(fmt::Display::fmt)
  }

  /// Show [`fallback_with`](Parser::fallback_with) value in `--help` using [`Debug`](fmt::Debug) representation
  ///
  /// If fallback function fails - no value will show up
  #[cfg_attr(not(doctest), doc = include_str!("../docs2/deb_fallback_with.md"))]
  #[must_use]
  pub fn debug_fallback(self) -> Self
  where
    T: fmt::Debug,
  {
    self.format_fallback(fmt::Debug::fmt)
  }

  /// Show [`fallback_with`](Parser::fallback_with) value in `--help` using the provided formatting function.
  #[cfg_attr(not(doctest), doc = include_str!("../docs2/format_fallback_with.md"))]
  #[must_use]
  pub fn format_fallback(mut self, format: impl Fn(&T, &mut fmt::Formatter<'_>) -> fmt::Result) -> Self {
    if let Ok(fallback) = (self.0.fallback)() {
      self.0.value_str = describe_fallback(&fallback, format);
    }
    self
  }
}

/// Parser fails with a message if check returns false, created with [`guard`](Parser::guard).
#[doc(hidden)]
#[derive(Debug)]
pub struct Guard<P, F> {
  /// Parser for the value
  pub(super) inner:   P,
  /// Function that accepts or rejects it
  pub(super) check:   F,
  /// Message for rejected values
  pub(super) message: &'static str,
}

impl<T, P, F> Parser<T> for Guard<P, F>
where
  P: Parser<T>,
  F: Fn(&T) -> bool,
{
  fn eval(&self, args: &mut State) -> Result<T, Error> {
    let parsed = self.inner.eval(args)?;
    if (self.check)(&parsed) {
      Ok(parsed)
    } else {
      Err(Error(Message::GuardFailed(args.current_index(), self.message)))
    }
  }

  fn meta(&self) -> Meta {
    self.inner.meta()
  }
}

/// Apply inner parser as many times as it succeeds while consuming something and return this
/// number
#[doc(hidden)]
#[derive(Debug)]
pub struct Count<P, T> {
  /// Parser for a single value
  pub(super) inner: P,
  /// Type of the value
  pub(super) ctx:   PhantomData<T>,
}

/// Run a parser for as long as it consumes something, hand every value to `keep`. A single value is
/// okay even if nothing is consumed.
fn eval_repeatedly<T, P>(inner: &P, args: &mut State, mut keep: impl FnMut(T)) -> Result<(), Error>
where
  P: Parser<T>,
{
  let mut current = args.len();
  let mut len = usize::MAX;
  while let Some(parsed) = parse_option(inner, &mut len, args, false)? {
    keep(parsed);
    if current == args.len() {
      break;
    }
    current = args.len();
  }
  Ok(())
}

impl<T, P> Parser<usize> for Count<P, T>
where
  P: Parser<T>,
{
  fn eval(&self, args: &mut State) -> Result<usize, Error> {
    let mut count = 0_usize;
    eval_repeatedly(&self.inner, args, |_parsed| count = count.saturating_add(1))?;
    Ok(count)
  }

  fn meta(&self) -> Meta {
    Meta::Many(Box::new(Meta::Optional(Box::new(self.inner.meta()))))
  }
}

/// Apply inner parser as many times as it succeeds while consuming something and return the last
/// value
#[doc(hidden)]
#[derive(Debug)]
pub struct Last<P> {
  /// Parser for a single value
  pub(super) inner: P,
}

impl<T, P> Parser<T> for Last<P>
where
  P: Parser<T>,
{
  fn eval(&self, args: &mut State) -> Result<T, Error> {
    let mut last = None;
    eval_repeatedly(&self.inner, args, |parsed| last = Some(parsed))?;
    last.map_or_else(|| self.inner.eval(args), Ok)
  }

  fn meta(&self) -> Meta {
    Meta::Many(Box::new(Meta::Required(Box::new(self.inner.meta()))))
  }
}

/// Apply inner parser, return a value in `Some` if items requested by it are all present, restore
/// and return `None` if any are missing. Created with [`optional`](Parser::optional). Implements [`catch`](Cx).
#[doc(hidden)]
#[derive(Debug)]
pub struct Optional<P> {
  /// Parser for the value
  pub(super) inner: P,
  /// Ignore values that fail to parse
  pub(super) catch: bool,
}

impl<T, P> Parser<Option<T>> for Optional<P>
where
  P: Parser<T>,
{
  fn eval(&self, args: &mut State) -> Result<Option<T>, Error> {
    let mut len = usize::MAX;
    parse_option(&self.inner, &mut len, args, self.catch)
  }

  fn meta(&self) -> Meta {
    Meta::Optional(Box::new(self.inner.meta()))
  }
}

impl<P> Cx<Optional<P>> {
  /// Handle parse failures for optional parsers
  ///
  /// Can be useful to decide to skip parsing of some items on a command line. When parser
  /// succeeds - `catch` version would return a value as usual if it fails - `catch` would restore
  /// all the consumed values and return None.
  ///
  /// `catch` won't catch errors related to partial/incomplete input, for example a named argument
  /// that lacks a value (`--name` where parser expects `--name Alice`) or a positional item that
  /// parser expects to be after `--`.
  ///
  /// Several parsers implement this method: those created by [`optional`](Parser::optional), [`many`](Parser::many) and [`some`](Parser::some).
  /// Behavior should be identical for all of them.
  ///
  /// Those examples are very artificial and designed to show what difference `catch` makes, to
  /// actually parse arguments like in examples you should [`parse`](Parser::parse) or construct enum with
  /// alternative branches
  #[cfg_attr(not(doctest), doc = include_str!("../docs2/optional_catch.md"))]
  #[must_use]
  pub const fn catch(mut self) -> Self {
    self.0.catch = true;
    self
  }
}

/// try to parse
fn parse_option<P, T>(parser: &P, len: &mut usize, args: &mut State, catch: bool) -> Result<Option<T>, Error>
where
  P: Parser<T>,
{
  let original = args.clone();
  match parser.eval(args) {
    // we keep including values for as long as we consume values from the argument
    // list or at least one value
    Ok(parsed) => {
      let consumed = args.len() < *len;
      *len = args.len().min(*len);
      Ok(consumed.then_some(parsed))
    }
    Err(Error(message)) => {
      // this is safe to return Ok(None) in following scenarios
      // when inner parser never consumed anything and
      // 1. produced Error::Missing
      // 2. produced Error::Message(_, true)
      // 3. produced Error::Message and catch is enabled
      //
      // In all other scenarios we should return the original error
      //
      // When parser returns Ok(None) we should return the original arguments so if there's
      // anything left unconsumed - this won't be lost.
      let ignored = if matches!(message, Message::Missing(_)) {
        original.len() == args.len()
      } else {
        message.can_catch()
      };
      if !(ignored || (catch && !message.wrong_input())) {
        return Err(Error(message));
      }
      args.rewind(original);
      Ok(None)
    }
  }
}

/// Parser that returns a given value without consuming anything, created with [`pure`](crate::pure).
#[doc(hidden)]
#[derive(Debug)]
pub struct Pure<T>(pub(super) T);

impl<T: Clone + 'static> Parser<T> for Pure<T> {
  fn eval(&self, args: &mut State) -> Result<T, Error> {
    args.current = None;
    Ok(self.0.clone())
  }

  fn meta(&self) -> Meta {
    Meta::Skip
  }
}

/// Parser that makes a value without consuming anything, created with [`pure_with`](crate::pure_with).
#[doc(hidden)]
#[derive(Debug)]
pub struct PureWith<T, F, E>(pub(super) F)
where
  F: Fn() -> Result<T, E>,
  E: ToString;

impl<T: Clone + 'static, F: Fn() -> Result<T, E>, E: ToString> Parser<T> for PureWith<T, F, E> {
  fn eval(&self, _args: &mut State) -> Result<T, Error> {
    (self.0)().map_err(|error| Error(Message::PureFailed(error.to_string())))
  }

  fn meta(&self) -> Meta {
    Meta::Skip
  }
}

/// Parser that fails without consuming any input, created with [`fail`](crate::fail).
#[doc(hidden)]
#[derive(Debug)]
pub struct Fail<T> {
  /// Message for the user
  pub(super) message: &'static str,
  /// Type of the value it never produces
  pub(super) ctx:     PhantomData<T>,
}

impl<T> Parser<T> for Fail<T> {
  fn eval(&self, args: &mut State) -> Result<T, Error> {
    args.current = None;
    Err(Error(Message::ParseFail(self.message)))
  }

  fn meta(&self) -> Meta {
    Meta::Skip
  }
}

/// Parser that transforms parsed value with a function, created with [`map`](Parser::map).
#[doc(hidden)]
#[derive(Debug)]
pub struct Map<T, P, F, R> {
  /// Parser for the original value
  pub(super) inner:   P,
  /// Function to apply
  pub(super) mapping: F,
  /// Types of the function
  pub(super) ctx:     PhantomData<(T, R)>,
}

impl<P, T, F, R> Parser<R> for Map<T, P, F, R>
where
  F: Fn(T) -> R,
  P: Parser<T> + Sized,
{
  fn eval(&self, args: &mut State) -> Result<R, Error> {
    self.inner.eval(args).map(&self.mapping)
  }

  fn meta(&self) -> Meta {
    self.inner.meta()
  }
}

/// Create parser from a function, [`construct!`](crate::construct!) uses it internally
#[doc(hidden)]
#[derive(Debug)]
pub struct Con<P> {
  /// inner parser closure
  pub inner:    P,
  /// metas for inner parsers
  pub meta:     Meta,
  /// To produce a better error messages while parsing constructed values we want to look at all
  /// the items so values that can be consumed are consumed autocomplete relies on the same logic
  ///
  /// However when dealing with adjacent restriction detecting the first item relies on failing
  /// fast
  pub failfast: bool,
}

impl<T, P> Parser<T> for Con<P>
where
  P: Fn(bool, &mut State) -> Result<T, Error>,
{
  fn eval(&self, args: &mut State) -> Result<T, Error> {
    let outcome = (self.inner)(self.failfast, args);
    args.current = None;
    outcome
  }

  fn meta(&self) -> Meta {
    self.meta.clone()
  }
}

impl<T> Cx<Con<T>> {
  /// Automagically restrict the inner parser scope to accept adjacent values only
  ///
  /// `adjacent` can solve surprisingly wide variety of problems: sequential command chaining,
  /// multi-value arguments, option-structs to name a few. If you want to run a parser on a
  /// sequential subset of arguments - `adjacent` might be able to help you. Check the examples
  /// for better intuition.
  ///
  /// Let's consider two examples with consumed items marked in bold and constructor containing
  /// parsers for `-c` and `-d`.
  ///
  /// - <code>**-a** -b **-c** -d</code>
  /// - <code>**-a** **-c** -b -d</code>
  ///
  /// In the first example `-b` breaks the adjacency for all the consumed items so parsing will
  /// fail, while here in the second one all the consumed items are adjacent to each other so
  /// parsing will succeed.
  ///
  /// The parser must start with a required item such as a flag or a positional one, parsing fails
  /// with a message about it otherwise.
  ///
  /// # Multi-value arguments
  ///
  /// Parsing things like `--point X Y Z`
  #[cfg_attr(not(doctest), doc = include_str!("../docs2/adjacent_struct_0.md"))]
  /// # Structure groups
  ///
  /// Parsing things like `--rect --width W --height H --rect --height H --width W`
  #[cfg_attr(not(doctest), doc = include_str!("../docs2/adjacent_struct_1.md"))]
  /// # Chaining commands
  /// This example explains [`adjacent`](Cx), but the same idea holds. Parsing things like
  /// `cmd1 --arg1 cmd2 --arg2 --arg3 cmd3 --flag`
  #[cfg_attr(not(doctest), doc = include_str!("../docs2/adjacent_command.md"))]
  /// # Capturing everything between markers
  ///
  /// Parsing things like `find . --exec foo {} -bar ; --more`
  #[cfg_attr(not(doctest), doc = include_str!("../docs2/adjacent_struct_3.md"))]
  /// # Multi-value arguments with optional flags
  ///
  /// Parsing things like `--foo ARG1 --flag --inner ARG2`
  ///
  /// So you can parse things while parsing things. Not sure why you might need this, but you can
  /// :)
  #[cfg_attr(not(doctest), doc = include_str!("../docs2/adjacent_struct_4.md"))]
  /// # Performance and other considerations
  ///
  /// `bpaf` can run adjacently restricted parsers multiple times to refine the guesses. It's
  /// best not to have complex inter-fields verification since they might trip up the detection
  /// logic: instead of restricting, for example "sum of two fields to be 5 or greater" *inside* the
  /// `adjacent` parser, you can restrict it *outside*, once `adjacent` done the parsing.
  ///
  /// There's also similar method [`adjacent`](Cx) that allows to restrict argument parser to work
  /// only for arguments where both key and a value are in the same shell word: `-f=bar` or `-fbar`,
  /// but not `-f bar`.
  #[must_use]
  pub fn adjacent(mut self) -> Cx<Adjacent<Con<T>>> {
    self.0.failfast = true;
    Cx(Adjacent {
      inner: self.0
    })
  }

  /// Left-anchored adjacency
  ///
  /// Like [`adjacent`](Cx), but the consumed block must begin at the current position with no unparsed
  /// items to its left, so the parser stops looking past the first gap rather than scanning for a
  /// block further to the right.
  #[must_use]
  pub fn start_adjacent(mut self) -> Cx<StartAdjacent<Con<T>>> {
    self.0.failfast = true;
    Cx(StartAdjacent {
      inner: self.0
    })
  }
}

/// Parser that replaces metavar placeholders with actual info in shell completion
#[cfg(feature = "autocomplete")]
#[doc(hidden)]
#[derive(Debug)]
pub struct Complete<P, F> {
  /// Parser for the value
  pub(super) inner: P,
  /// Function that suggests possible values
  pub(super) op:    F,
  /// Group for those values
  pub(super) group: Option<String>,
}

#[cfg(feature = "autocomplete")]
impl<P, F> Cx<Complete<P, F>> {
  /// Attach group name to parsed values
  #[must_use]
  pub fn group(mut self, group: impl Into<String>) -> Self {
    self.0.group = Some(group.into());
    self
  }
}

#[cfg(feature = "autocomplete")]
impl<P, T, F, M> Parser<T> for Complete<P, F>
where
  P: Parser<T> + Sized,
  M: Into<String>,
  F: Fn(&T) -> Vec<(M, Option<M>)>,
{
  fn eval(&self, args: &mut State) -> Result<T, Error> {
    // metavars added by inner parser, if any, are in `added`
    let (outcome, added) = args.isolate_comps(|state| self.inner.eval(state));
    let depth = args.depth();
    let Some(comp) = args.comp_mut() else {
      return outcome;
    };

    // completion function generates suggestions based on the parsed inner value, for
    // that there must be a parsed value
    let Ok(ref parsed) = outcome else {
      comp.extend_comps(added);
      return outcome;
    };
    for candidate in added {
      let Some(is_argument) = candidate.is_metavar() else {
        comp.push_comp(candidate);
        continue;
      };
      let suggestions = (self.op)(parsed);
      // strip metavar when completion makes a single good suggestion
      if suggestions.len() != 1 {
        comp.push_comp(candidate);
      }
      for (replacement, description) in suggestions {
        comp.push_value(
          replacement.into(),
          description.map(Into::into),
          self.group.clone(),
          depth,
          is_argument,
        );
      }
    }
    outcome
  }

  fn meta(&self) -> Meta {
    self.inner.meta()
  }
}

/// Parser restricted to items next to each other, created with [`adjacent`](Cx::adjacent)
#[doc(hidden)]
#[derive(Debug)]
pub struct Adjacent<P> {
  /// Parser to restrict
  pub(super) inner: P,
}

/// Left-anchored sibling of [`Adjacent`] produced by [`start_adjacent`](Cx::start_adjacent): the consumed block must
/// begin at the current position with nothing unparsed to its left.
#[doc(hidden)]
#[derive(Debug)]
pub struct StartAdjacent<P> {
  /// Parser to restrict
  pub(super) inner: P,
}

impl<P, T> Parser<T> for Adjacent<P>
where
  P: Parser<T> + Sized,
{
  fn eval(&self, args: &mut State) -> Result<T, Error> {
    eval_adjacent_block(&self.inner, args, false)
  }

  fn meta(&self) -> Meta {
    Meta::Adjacent(Box::new(self.inner.meta()))
  }
}

impl<P, T> Parser<T> for StartAdjacent<P>
where
  P: Parser<T> + Sized,
{
  fn eval(&self, args: &mut State) -> Result<T, Error> {
    eval_adjacent_block(&self.inner, args, true)
  }

  fn meta(&self) -> Meta {
    Meta::Adjacent(Box::new(self.inner.meta()))
  }
}

/// Shared evaluation for [`Adjacent`] and [`StartAdjacent`] (`anchored`).
///
/// The two differ only in what happens when a candidate block begins at a _present_ value we can't
/// parse: a regular adjacent block skips it and keeps scanning rightward, while a left-anchored
/// block is done — any block further right would have unparsed items to its left.
fn eval_adjacent_block<P, T>(inner: &P, args: &mut State, anchored: bool) -> Result<T, Error>
where
  P: Parser<T> + Sized,
{
  let inner_meta = inner.meta();
  let Some(first_item) = inner_meta.first_item() else {
    let message = Doc::from("bpaf usage BUG: adjacent should start with a required argument");
    return Err(Error(Message::ParseFailure(ParseFailure::Stderr(message))));
  };
  let mut best = Box::new(Attempt {
    consumed: 0,
    args:     args.clone(),
    error:    Error::missing(args, first_item.clone()),
  });

  let width = first_item.width();
  for start in args.block_starts(width) {
    // since we only want to parse things to the right of the first item we perform
    // parsing in two passes:
    // - try to run the parser showing only single argument available at all the indices
    // - try to run the parser showing starting at that argument and to the right of it
    // this means constructing argument parsers from req flag and positional works as
    // expected:
    // consider examples "42 -n" and "-n 42"
    // without multi step approach first command line also parses into 42
    let mut scratch = args.clone();
    scratch.set_scope(start..start.saturating_add(width));
    let before = scratch.len();
    let _outcome: Result<T, Error> = inner.eval(&mut scratch);

    // Inner parser must begin at this present item
    if before != scratch.len() {
      match eval_candidate(inner, args, start) {
        Ok((parsed, mut state)) => {
          state.set_scope(args.scope());
          *args = state;
          return Ok(parsed);
        }
        Err(attempt) if attempt.consumed > best.consumed => best = attempt,
        Err(_) => {}
      }
    }

    // A regular adjacent block keeps scanning rightward; a left-anchored block is finished — its
    // block must begin at the first still-present item.
    if anchored {
      break;
    }
  }

  *args = best.args;
  Err(best.error)
}

/// Failed attempt to parse a block of adjacent items
struct Attempt {
  /// Number of items parser consumed before failing
  consumed: usize,
  /// State after that
  args:     State,
  /// Reason for failing
  error:    Error,
}

/// Parse a block of adjacent items that starts at a fixed position
#[allow(
  clippy::single_call_fn,
  reason = "narrowing the scope of a single block is a loop of its own inside of the loop over possible blocks"
)]
fn eval_candidate<P, T>(inner: &P, args: &State, start: usize) -> Result<(T, State), Box<Attempt>>
where
  P: Parser<T> + Sized,
{
  let mut candidate = args.clone();
  candidate.set_scope(start..args.scope().end);
  let before = candidate.len();
  // values consumed by adjacent must be actually adjacent - if a scope contains
  // already parsed values inside we need to trim it
  if candidate.scope().len() > before {
    candidate.set_scope(candidate.adjacently_available_from(start));
  }
  loop {
    let parsed = match inner.eval(&mut candidate) {
      Ok(parsed) => parsed,
      Err(error) => {
        return Err(Box::new(Attempt {
          consumed: before.saturating_sub(candidate.len()),
          args: candidate,
          error,
        }));
      }
    };
    // there's a smaller adjacent scope, we must try it before returning.
    let Some(narrow) = candidate.adjacent_scope(args) else {
      return Ok((parsed, candidate));
    };
    candidate = args.clone();
    candidate.set_scope(narrow);
  }
}

impl<T> Parser<T> for Box<dyn Parser<T>> {
  fn eval(&self, args: &mut State) -> Result<T, Error> {
    self.as_ref().eval(args)
  }

  fn meta(&self) -> Meta {
    self.as_ref().meta()
  }
}

impl<T> fmt::Debug for dyn Parser<T> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_tuple("Parser").field(&self.meta()).finish()
  }
}
