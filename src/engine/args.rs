//! Command line arguments and the state of parsing them.

use std::env;
use std::ffi::OsStr;
use std::ffi::OsString;
use std::fmt;
#[cfg(feature = "autocomplete")]
use std::mem;
use std::ops::Range;
use std::path::Path;
use std::rc::Rc;

use super::arg::Arg;
use super::arg::Dashed;
use super::arg::split_os_argument;
#[cfg(feature = "autocomplete")]
use super::complete_gen::Comp;
#[cfg(feature = "autocomplete")]
use super::complete_gen::Complete;
#[cfg(feature = "autocomplete")]
use super::complete_run::ArgScanner;
#[cfg(feature = "autocomplete")]
use super::complete_run::Scanned;
use super::error::Ambiguity;
use super::error::Error;
use super::error::Message;
use super::item::Item;
use super::meta_help::Metavar;
use super::params::Named;

/// All currently present command line parameters with some extra metainfo
///
/// Use it for unit tests and manual parsing. For production use you would want to replace the
/// program name with [`set_name`](Args::set_name), but for tests passing a slice of strings to
/// [`run_inner`](crate::OptionParser::run_inner) is usually more convenient.
///
///
/// The easiest way to create `Args` is by using its `From` instance.
/// ```rust
/// # use bpaf::*;
/// let parser = short('f').switch().to_options();
/// let value = parser.run_inner(Args::from(&["-f"])).unwrap();
/// assert!(value);
///
/// // this also works
/// let value = parser.run_inner(&["-f"]).unwrap();
/// assert!(value);
/// ```
pub struct Args<'a> {
  /// Arguments, not including the program name.
  items: Box<dyn ExactSizeIterator<Item = OsString> + 'a>,
  /// Program name.
  name:  Option<String>,
  /// Completion protocol requested by a test.
  #[cfg(feature = "autocomplete")]
  c_rev: Option<usize>,
}

impl fmt::Debug for Args<'_> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("Args")
      .field("items", &self.items.len())
      .field("name", &self.name)
      .finish_non_exhaustive()
  }
}

impl<'a> Args<'a> {
  /// Enable completions with custom output revision style
  ///
  /// Use revision 0 if you want to test completion mechanism
  ///
  /// ```rust
  /// # use bpaf::*;
  /// let parser = short('f').switch().to_options();
  /// // ask bpaf to produce more input from "-", for
  /// // suggesting new items use "" at the end
  /// let r = parser.run_inner(Args::from(&["-"]).set_comp(0)).unwrap_err().into_stdout();
  /// assert_eq!(r.as_deref(), Ok("-f"));
  /// ```
  ///
  /// Note to self: shell passes "" as a parameter in situations like foo `--bar TAB`, bpaf
  /// completion stubs adopt this conventions add pass it along. This is needed so completer can
  /// tell the difference between `--bar` being completed or an argument to it in the example
  /// above.
  #[cfg(feature = "autocomplete")]
  #[must_use]
  pub const fn set_comp(mut self, rev: usize) -> Self {
    self.c_rev = Some(rev);
    self
  }

  /// Add an application name for args created from custom input
  /// ```rust
  /// # use bpaf::*;
  /// let parser = short('f').switch().to_options();
  /// let r = parser
  ///   .run_inner(Args::from(&["--help"]).set_name("my_app"))
  ///   .unwrap_err()
  ///   .into_stdout();
  /// # drop(r);
  /// ```
  #[must_use]
  pub fn set_name(mut self, name: &str) -> Self {
    self.name = Some(name.to_owned());
    self
  }

  /// Get a list of command line arguments from OS
  #[must_use]
  #[allow(
    clippy::single_call_fn,
    reason = "programs that control their own output call this before `run_inner`, only `run` needs it here"
  )]
  pub fn current_args() -> Self {
    let mut current = env::args_os();
    let program = current.next();
    let name = program.as_deref().and_then(|path| Path::new(path).file_name()?.to_str());
    Self {
      name: name.map(str::to_owned),
      ..Self::new(current)
    }
  }

  /// Arguments without a program name
  fn new(items: impl ExactSizeIterator<Item = OsString> + 'a) -> Self {
    Self {
      items: Box::new(items),
      name: None,
      #[cfg(feature = "autocomplete")]
      c_rev: None,
    }
  }
}

impl<const N: usize> From<&'static [&'static str; N]> for Args<'_> {
  fn from(words: &'static [&'static str; N]) -> Self {
    Self::new(words.iter().map(OsString::from))
  }
}

impl<'a> From<&'a [&'a OsStr]> for Args<'a> {
  fn from(words: &'a [&'a OsStr]) -> Self {
    Self::new(words.iter().map(OsString::from))
  }
}

impl<'a> From<&'a [&'a str]> for Args<'a> {
  fn from(words: &'a [&'a str]) -> Self {
    Self::new(words.iter().map(OsString::from))
  }
}

impl<'a> From<&'a [String]> for Args<'a> {
  fn from(words: &'a [String]) -> Self {
    Self::new(words.iter().map(OsString::from))
  }
}

impl<'a> From<&'a [OsString]> for Args<'a> {
  fn from(words: &'a [OsString]) -> Self {
    Self::new(words.iter().cloned())
  }
}

/// Shows which alternative branch parsed the argument
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
enum ItemState {
  /// Value is yet to be parsed
  Unparsed,
  /// Both branches succeeded, first parser was taken in favor of the second one
  Conflict(usize),
  /// Value was parsed
  Parsed,
}

impl ItemState {
  /// Is the item still available for parsing?
  const fn present(self) -> bool {
    match self {
      Self::Unparsed | Self::Conflict(_) => true,
      Self::Parsed => false,
    }
  }
}

/// Split a word such as `-abc` into flags `-a -b -c` or an argument `-a bc`
///
/// block can start with 0 or more short flags
/// followed by zero or one short argument, possibly with a body
#[allow(
  clippy::single_call_fn,
  reason = "the four ways to read a group of letters are a decision table that depends on names only, not on the rest of the arguments"
)]
fn disambiguate_short(os: OsString, short: &str, short_flags: &[char], short_args: &[char], items: &mut Vec<Arg>) -> Option<Ambiguity> {
  let mut letters = short.chars();
  let first = letters.next()?;
  let rest = letters.as_str();
  // shortcircuit single character short options
  let Some(second) = rest.chars().next() else {
    items.push(Arg::Short(first, false, os));
    return None;
  };

  let mut flags = Vec::new();
  let mut unparsed = short.chars();
  while let Some(letter) = unparsed.next() {
    match (short_flags.contains(&letter), short_args.contains(&letter)) {
      // short name that can be flag, first one contains the original os string for error message
      // and anywhere purposes
      (true, false) => {
        let original = if flags.is_empty() { os.clone() } else { OsString::new() };
        flags.push(Arg::Short(letter, false, original));
      }

      // short name that can be argument
      (false, true) => {
        let body = unparsed.as_str();
        flags.push(Arg::Short(letter, !body.is_empty(), os));
        if !body.is_empty() {
          flags.push(Arg::Word(body.into()));
        }
        break;
      }

      // neither is valid and there's more than one character. fallback to using it as a Word
      (false, false) => {
        flags = vec![Arg::Word(os)];
        break;
      }

      // ambiguity, this is bad
      (true, true) => {
        flags.push(Arg::Word(os));
        items.extend(flags);
        return Some(Ambiguity {
          first,
          second,
          rest: rest.to_owned(),
        });
      }
    }
  }
  items.extend(flags);
  None
}

/// Origin of the single value currently being converted.
#[derive(Debug, Clone, Copy)]
pub(super) enum ValueSource {
  /// A positional word, command, or flag.
  Item(usize),
  /// A value consumed together with its preceding short or long option.
  Named(usize),
  /// The first configured variable with a value.
  Environment(&'static str),
}

/// Command line arguments and which of them are parsed already
#[derive(Clone, Debug)]
#[doc(hidden)]
pub struct State {
  /// list of all available command line arguments, in `Rc` for cheap cloning
  pub(super) items: Rc<[Arg]>,

  /// What happened to each of those arguments
  progress: Vec<ItemState>,

  /// performance optimization mostly - tracks removed item and gives cheap `is_empty` and len
  remaining: usize,

  /// Source for conversion diagnostics, cleared when a parser combines items.
  pub(super) current: Option<ValueSource>,

  /// path to current command, "deeper" parser should win in `or_else` branches
  pub(super) path: Vec<String>,

  /// Completions collected so far, only when shell asks for them
  #[cfg(feature = "autocomplete")]
  comp: Option<Complete>,

  /// Describes scope current parser will be consuming elements from. Usually it will be
  /// considering the whole sequence of (unconsumed) arguments, but for "adjacent"
  /// scope starts on the right of the first consumed item and might end before the end
  /// of the list, similarly for "commands"
  scope: Range<usize>,
}

/// Reason to stop splitting the arguments before the last one
#[derive(Debug, Eq, PartialEq)]
pub(super) enum Interruption {
  /// Argument can be split in two different ways.
  Ambiguity(Ambiguity),
  /// Shell asks for a completion script, there is nothing to parse.
  #[cfg(feature = "autocomplete")]
  Script(String),
}

impl State {
  /// Split the arguments. Scan can stop early, the state covers everything before that point.
  #[allow(
    clippy::single_call_fn,
    reason = "scanning turns raw arguments into parser state and is tested without any parser"
  )]
  pub(super) fn construct(args: Args<'_>, short_flags: &[char], short_args: &[char]) -> (Self, Option<Interruption>) {
    let mut items = Vec::new();
    let mut separator = None;
    let mut interruption = None;

    #[cfg(feature = "autocomplete")]
    let mut scanner = ArgScanner {
      revision: args.c_rev,
      name:     args.name.as_deref(),
    };

    for os in args.items {
      if separator.is_some() {
        items.push(Arg::PosWord(os));
        continue;
      }

      #[cfg(feature = "autocomplete")]
      match scanner.check_next(&os) {
        Scanned::Script(script) => {
          interruption = Some(Interruption::Script(script));
          break;
        }
        Scanned::Revision => continue,
        Scanned::Argument => {}
      }

      match split_os_argument(&os) {
        Some(Dashed::Short(short)) => {
          interruption = disambiguate_short(os, &short, short_flags, short_args, &mut items).map(Interruption::Ambiguity);
        }
        Some(Dashed::ShortValue(short, body)) => {
          items.push(Arg::Short(short, true, os));
          items.push(Arg::Value(body));
        }
        Some(Dashed::Long(long, body)) => {
          items.push(Arg::Long(long, body.is_some(), os));
          items.extend(body.map(Arg::Value));
        }
        // handle "--" specifically as "end of flags" marker
        None if os == "--" => {
          separator = Some(items.len());
          items.push(Arg::PosWord(os));
        }
        // something that is not a short or long flag, keep them as positionals
        None => items.push(Arg::Word(os)),
      }
      if interruption.is_some() {
        break;
      }
    }

    // shell can be asking to complete `--` itself
    #[cfg(feature = "autocomplete")]
    if scanner.revision.is_some() {
      separator = separator.filter(|ix| ix.saturating_add(1) != items.len());
    }

    let progress = (0..items.len())
      .map(|ix| {
        if separator == Some(ix) {
          ItemState::Parsed
        } else {
          ItemState::Unparsed
        }
      })
      .collect::<Vec<_>>();
    let state = Self {
      remaining: progress.iter().filter(|one| one.present()).count(),
      progress,
      scope: 0..items.len(),
      items: items.into(),
      current: None,
      #[cfg(feature = "autocomplete")]
      comp: scanner.revision.map(Complete::new),
      path: args.name.into_iter().collect(),
    };
    (state, interruption)
  }

  /// Check if item at ixth position is still present (was not parsed)
  pub(super) fn present(&self, ix: usize) -> Option<bool> {
    Some(self.progress.get(ix)?.present())
  }

  /// Number of commands around the current parser
  pub(super) const fn depth(&self) -> usize {
    self.path.len()
  }

  /// creates iterator over remaining elements
  pub(super) fn items_iter(&self) -> impl Iterator<Item = (usize, &Arg)> {
    self.scope.clone().filter_map(move |ix| Some((ix, self.get(ix)?)))
  }

  /// Position of the current value if it came from the argument list.
  pub(super) const fn current_index(&self) -> Option<usize> {
    match self.current {
      Some(ValueSource::Item(index) | ValueSource::Named(index)) => Some(index),
      Some(ValueSource::Environment(_)) | None => None,
    }
  }

  /// Mark an item as parsed
  pub(super) fn remove(&mut self, index: usize) {
    if self.get(index).is_some()
      && let Some(one) = self.progress.get_mut(index)
    {
      *one = ItemState::Parsed;
      self.current = Some(ValueSource::Item(index));
      self.remaining = self.remaining.saturating_sub(1);
    }
  }

  /// Compare two successful branches: was the left most item consumed by this one and where is it?
  pub(super) fn pick_winner(&self, other: &Self) -> (bool, Option<usize>) {
    self
      .progress
      .iter()
      .zip(&other.progress)
      .position(|(this, that)| this.present() != that.present())
      .map_or((true, None), |ix| (self.present(ix) == Some(false), Some(ix)))
  }

  /// find first saved conflict
  pub(super) fn conflict(&self) -> Option<(usize, usize)> {
    let (ix, _) = self.items_iter().next()?;
    let ItemState::Conflict(winner) = *self.progress.get(ix)? else {
      return None;
    };
    Some((ix, winner))
  }

  /// Remember items only the other branch could consume
  pub(super) fn save_conflicts(&mut self, loser: &Self, win: usize) {
    for (mine, theirs) in self.progress.iter_mut().zip(&loser.progress) {
      if mine.present() && !theirs.present() {
        *mine = ItemState::Conflict(win);
      }
    }
  }

  /// Is everything in scope consumed?
  pub(super) const fn is_empty(&self) -> bool {
    self.remaining == 0
  }

  /// Number of items in scope that are not consumed yet
  pub(super) const fn len(&self) -> usize {
    self.remaining
  }

  /// Get an argument from a scope that was not consumed yet
  pub(super) fn get(&self, ix: usize) -> Option<&Arg> {
    (self.scope.contains(&ix) && self.present(ix)?).then(|| self.items.get(ix))?
  }

  /// Narrow down scope of &self to adjacently consumed values compared to original.
  pub(super) fn adjacent_scope(&self, original: &Self) -> Option<Range<usize>> {
    // starting at the beginning of the scope look for the first mismatch
    // once there's a mismatch we have the scope we are looking for:
    // all the adjacent items consumed in this. It doesn't make sense to remove it if
    // it matches the original scope though...
    let start = self.scope.start;
    let consumed = self
      .progress
      .iter()
      .zip(&original.progress)
      .skip(start)
      .position(|(this, that)| this.present() && that.present())?;
    let proposed = start..start.saturating_add(consumed);
    (self.scope != proposed).then_some(proposed)
  }

  /// Get a scope for an adjacently available block of item starting at start
  pub(super) fn adjacently_available_from(&self, start: usize) -> Range<usize> {
    let size = self.progress.iter().skip(start).take_while(|one| one.present()).count();
    start..start.saturating_add(size)
  }

  /// Positions where a block that starts with an item of this width can start
  pub(super) fn block_starts(&self, width: usize) -> Vec<usize> {
    (0..=self.scope.end)
      .take_while(|start| start.saturating_add(width) <= self.items.len())
      .filter(|start| self.present(*start) == Some(true))
      .collect()
  }

  /// Range of items current parser works with
  pub(super) fn scope(&self) -> Range<usize> {
    self.scope.clone()
  }

  /// Mark everything outside of `range` as removed
  pub(super) fn set_scope(&mut self, scope: Range<usize>) {
    self.remaining = scope.clone().filter(|ix| self.present(*ix) == Some(true)).count();
    self.scope = scope;
  }

  /// Get a short or long flag: `-f` / `--flag`
  ///
  /// Returns false if value isn't present
  pub(super) fn take_flag(&mut self, named: &Named) -> bool {
    let found = self.items_iter().find(|&(_, arg)| named.matches_arg(arg, false));
    let Some((ix, _)) = found else {
      return false;
    };
    self.remove(ix);
    true
  }

  /// get a short or long arguments
  ///
  /// Returns Ok(None) if flag isn't present
  /// Returns Err if flag is present but value is either missing or strange.
  pub(super) fn take_arg(&mut self, named: &Named, adjacent: bool, metavar: Metavar) -> Result<Option<OsString>, Error> {
    let found = self.items_iter().find(|&(_, arg)| named.matches_arg(arg, adjacent));
    let Some((key_ix, _)) = found else {
      return Ok(None);
    };

    let val_ix = key_ix.saturating_add(1);
    let Some(&(Arg::Word(ref word) | Arg::Value(ref word))) = self.get(val_ix) else {
      return Err(Error(Message::NoArgument(key_ix, metavar)));
    };
    let taken = word.clone();
    self.remove(key_ix);
    self.remove(val_ix);
    self.current = Some(ValueSource::Named(val_ix));
    Ok(Some(taken))
  }

  /// gets first positional argument present along with an indicator if it goes after `--`
  ///
  /// returns Err if there are none
  pub(super) fn take_positional_word(&mut self, metavar: Metavar) -> Result<(bool, OsString), Error> {
    let found = self.items_iter().find_map(|(ix, arg)| match *arg {
      Arg::Word(ref word) => Some((ix, false, word.clone())),
      Arg::PosWord(ref word) => Some((ix, true, word.clone())),
      Arg::Short(..) | Arg::Long(..) | Arg::Value(_) => None,
    });
    let Some((ix, strict, word)) = found else {
      return Err(Error::missing(self, Item::Positional {
        help: None,
        metavar,
      }));
    };
    self.remove(ix);
    Ok((strict, word))
  }

  /// take a static string argument from the first present argument
  pub(super) fn take_cmd(&mut self, word: &str) -> bool {
    let found = self.items_iter().next().filter(|&(_, arg)| match *arg {
      Arg::Word(ref text) | Arg::Short(_, _, ref text) | Arg::Long(_, false, ref text) => text == word,
      Arg::Long(_, true, _) | Arg::Value(_) | Arg::PosWord(_) => false,
    });
    let position = found.map(|(ix, _)| ix);
    self.current = None;
    if let Some(ix) = position {
      self.remove(ix);
    }
    position.is_some()
  }

  /// Is there a positional item being completed already?
  #[cfg(feature = "autocomplete")]
  pub(super) fn check_no_pos_ahead(&self) -> bool {
    self.comp.as_ref().is_some_and(|comp| comp.no_pos_ahead)
  }

  /// Don't suggest any more positional items
  #[cfg(feature = "autocomplete")]
  pub(super) const fn set_no_pos_ahead(&mut self) {
    if let Some(ref mut comp) = self.comp {
      comp.no_pos_ahead = true;
    }
  }

  /// check if bpaf tries to complete last consumed element
  #[cfg(feature = "autocomplete")]
  pub(super) fn touching_last_remove(&self) -> bool {
    self.comp.is_some() && self.current_index().map(|ix| ix.saturating_add(1)) == Some(self.items.len())
  }

  /// Completions collected so far, when enabled
  #[cfg(feature = "autocomplete")]
  pub(super) const fn comp_mut(&mut self) -> Option<&mut Complete> {
    self.comp.as_mut()
  }

  /// Completions collected so far, when enabled
  #[cfg(feature = "autocomplete")]
  pub(super) const fn comp_ref(&self) -> Option<&Complete> {
    self.comp.as_ref()
  }

  /// Go back to an earlier state, only the completions collected since then are kept
  pub(super) fn rewind(&mut self, original: Self) {
    #[cfg(feature = "autocomplete")]
    let comp = self.comp.take();
    *self = original;
    #[cfg(feature = "autocomplete")]
    {
      self.comp = comp;
    }
  }

  /// Take completions from a failed attempt, nothing else from it is kept
  #[cfg(feature = "autocomplete")]
  pub(super) const fn swap_comps(&mut self, other: &mut Self) {
    mem::swap(&mut self.comp, &mut other.comp);
  }

  /// Run a parser and get the completions it adds separately from the existing ones
  #[cfg(feature = "autocomplete")]
  pub(super) fn isolate_comps<T>(&mut self, parse: impl FnOnce(&mut Self) -> T) -> (T, Vec<Comp>) {
    let existing = self.comp.as_mut().map(Complete::take_comps);
    let outcome = parse(self);
    let added = self.comp.as_mut().map_or_default(Complete::take_comps);
    if let Some(ref mut comp) = self.comp {
      comp.extend_comps(existing.unwrap_or_default());
    }
    (outcome, added)
  }
}

#[cfg(test)]
mod tests {
  use std::ffi::OsString;

  use strict_test_support::ComparisonFailure;
  use strict_test_support::ensure_eq;

  use super::Ambiguity;
  use super::Args;
  use super::Interruption;
  use super::State;
  use crate::engine::arg::Arg;
  use crate::engine::error::Error;
  use crate::engine::meta_help::Metavar;
  use crate::engine::params::Named;
  use crate::long;
  use crate::short;

  /// Placeholder for every value.
  const META: Metavar = Metavar("M");

  /// What parsing steps produced, in order.
  type Steps = Vec<Step>;

  /// Outcome of running several parsing steps.
  type StateCheck = Result<(), ComparisonFailure<Steps, Steps>>;

  /// Outcome of a single parsing step, along with a way to see if there's anything left.
  #[derive(Debug, PartialEq, Eq)]
  enum Step {
    /// Outcome of looking for a flag or a command.
    Found(bool),
    /// Value of an argument or a positional item.
    Value(OsString),
    /// Argument or positional item is not available.
    Unavailable,
    /// Is everything consumed?
    Empty(bool),
  }

  /// Arguments being consumed along with the outcomes so far.
  struct Scenario {
    /// Parsing state.
    state: State,
    /// Outcomes so far.
    steps: Steps,
  }

  impl Scenario {
    /// Look for a flag.
    fn flag(mut self, named: &Named) -> Self {
      self.steps.push(Step::Found(self.state.take_flag(named)));
      self
    }

    /// Look for a command.
    fn command(mut self, name: &str) -> Self {
      self.steps.push(Step::Found(self.state.take_cmd(name)));
      self
    }

    /// Look for an argument.
    fn argument(mut self, named: &Named, adjacent: bool) -> Self {
      let taken = self.state.take_arg(named, adjacent, META);
      self.push(taken)
    }

    /// Look for a positional item.
    fn positional(mut self) -> Self {
      let taken = self.state.take_positional_word(META).map(|(_strict, word)| Some(word));
      self.push(taken)
    }

    /// Remember a value.
    fn push(mut self, taken: Result<Option<OsString>, Error>) -> Self {
      self.steps.push(taken.ok().flatten().map_or(Step::Unavailable, Step::Value));
      self
    }

    /// Require exactly those outcomes.
    fn ensure(mut self, expected: Steps) -> StateCheck {
      self.steps.push(Step::Empty(self.state.is_empty()));
      ensure_eq(self.steps, expected, "every step consumes what it should").map(drop)
    }
  }

  /// Result of comparing two values of the same type.
  type Compared<T> = Result<(), Box<ComparisonFailure<T, T>>>;

  /// Start consuming arguments, with names used to split words such as `-abc`.
  fn scenario<const N: usize>(words: &'static [&'static str; N], flags: &[char], args: &[char]) -> (Scenario, Option<Interruption>) {
    let (state, interruption) = State::construct(Args::from(words), flags, args);
    let steps = Vec::new();
    let start = Scenario {
      state,
      steps,
    };
    (start, interruption)
  }

  /// Run several steps and require exactly those outcomes, none at all for arguments that can't be
  /// split.
  fn ensure_steps<const N: usize>(
    words: &'static [&'static str; N],
    flags: &[char],
    args: &[char],
    run: impl FnOnce(Scenario) -> Scenario,
    expected: Steps,
  ) -> StateCheck {
    match scenario(words, flags, args) {
      (start, None) => run(start).ensure(expected),
      (_, Some(_)) => ensure_eq(Vec::new(), expected, "arguments are not ambiguous").map(drop),
    }
  }

  /// A value some step produced.
  fn taken(text: &str) -> Step {
    Step::Value(OsString::from(text))
  }

  /// Require the argument `named` to consume all of `words` and produce `text`.
  fn ensure_argument<const N: usize>(words: &'static [&'static str; N], named: &Named, adjacent: bool, text: &str) -> StateCheck {
    ensure_steps(words, &[], &[], |start| start.argument(named, adjacent), vec![
      taken(text),
      Step::Empty(true),
    ])
  }

  /// Require the flag `named` and a positional item to consume all of `words`, the positional item
  /// produces `text`.
  fn ensure_flag_and_positional<const N: usize>(words: &'static [&'static str; N], named: &Named, text: &str) -> StateCheck {
    ensure_steps(words, &[], &[], |start| start.flag(named).positional(), vec![
      Step::Found(true),
      taken(text),
      Step::Empty(true),
    ])
  }

  #[test]
  fn long_arg() -> StateCheck {
    ensure_argument(&["--speed", "12"], &long("speed").0, false, "12")
  }

  #[test]
  fn long_flag_and_positional() -> StateCheck {
    ensure_flag_and_positional(&["--speed", "12"], &long("speed").0, "12")
  }

  #[test]
  fn multiple_short_flags() -> StateCheck {
    let verbose = short('v').0;
    ensure_steps(
      &["-vvv"],
      &['v'],
      &[],
      |start| start.flag(&verbose).flag(&verbose).flag(&verbose).flag(&verbose),
      vec![
        Step::Found(true),
        Step::Found(true),
        Step::Found(true),
        Step::Found(false),
        Step::Empty(true),
      ],
    )
  }

  #[test]
  fn long_arg_with_equality() -> StateCheck {
    ensure_argument(&["--speed=12"], &long("speed").0, false, "12")
  }

  #[test]
  fn long_arg_with_equality_and_minus() -> StateCheck {
    ensure_argument(&["--speed=-12"], &long("speed").0, true, "-12")
  }

  #[test]
  fn short_arg_with_equality() -> StateCheck {
    ensure_argument(&["-s=12"], &short('s').0, false, "12")
  }

  #[test]
  fn short_arg_with_equality_and_minus() -> StateCheck {
    ensure_argument(&["-s=-12"], &short('s').0, false, "-12")
  }

  #[test]
  fn short_arg_with_equality_and_minus_is_adjacent() -> StateCheck {
    ensure_argument(&["-s=-12"], &short('s').0, true, "-12")
  }

  #[test]
  fn short_arg_without_equality() -> StateCheck {
    ensure_argument(&["-s", "12"], &short('s').0, false, "12")
  }

  #[test]
  fn separate_value_is_not_adjacent() -> StateCheck {
    ensure_steps(&["-s", "12"], &[], &[], |start| start.argument(&short('s').0, true), vec![
      Step::Unavailable,
      Step::Empty(false),
    ])
  }

  #[test]
  fn two_short_flags() -> StateCheck {
    ensure_steps(
      &["-s", "-v"],
      &[],
      &[],
      |start| start.flag(&short('s').0).flag(&short('v').0),
      vec![Step::Found(true), Step::Found(true), Step::Empty(true)],
    )
  }

  #[test]
  fn two_short_flags2() -> StateCheck {
    let (verbose, silent) = (short('v').0, short('s').0);
    ensure_steps(
      &["-s", "-v"],
      &[],
      &[],
      |start| start.flag(&verbose).flag(&verbose).flag(&silent).flag(&silent),
      vec![
        Step::Found(true),
        Step::Found(false),
        Step::Found(true),
        Step::Found(false),
        Step::Empty(true),
      ],
    )
  }

  #[test]
  fn command_with_flags() -> StateCheck {
    ensure_steps(
      &["cmd", "-s", "v"],
      &[],
      &[],
      |start| start.command("cmd").argument(&short('s').0, false),
      vec![Step::Found(true), taken("v"), Step::Empty(true)],
    )
  }

  #[test]
  fn command_and_positional() -> StateCheck {
    ensure_steps(
      &["cmd", "pos"],
      &[],
      &[],
      |start| start.command("other").command("cmd").positional(),
      vec![Step::Found(false), Step::Found(true), taken("pos"), Step::Empty(true)],
    )
  }

  #[test]
  fn positionals_after_double_dash1() -> StateCheck {
    ensure_flag_and_positional(&["-v", "--", "-x"], &short('v').0, "-x")
  }

  #[test]
  fn positionals_after_double_dash2() -> StateCheck {
    ensure_steps(
      &["-v", "--", "-x"],
      &[],
      &[],
      |start| start.positional().flag(&short('x').0).flag(&short('v').0),
      vec![taken("-x"), Step::Found(false), Step::Found(true), Step::Empty(true)],
    )
  }

  #[test]
  fn positionals_after_double_dash3() -> StateCheck {
    ensure_steps(
      &["-v", "12", "--", "-x"],
      &[],
      &[],
      |start| start.argument(&short('v').0, false).positional(),
      vec![taken("12"), taken("-x"), Step::Empty(true)],
    )
  }

  #[test]
  fn ambiguity_towards_flag() -> StateCheck {
    ensure_steps(
      &["-abc"],
      &['a', 'b', 'c'],
      &[],
      |start| start.flag(&short('a').0).flag(&short('b').0).flag(&short('c').0),
      vec![Step::Found(true), Step::Found(true), Step::Found(true), Step::Empty(true)],
    )
  }

  #[test]
  fn ambiguity_towards_argument() -> StateCheck {
    ensure_steps(&["-abc"], &[], &['a'], |start| start.argument(&short('a').0, false), vec![
      taken("bc"),
      Step::Empty(true),
    ])
  }

  #[test]
  fn ambiguity_towards_error() -> Compared<Option<Interruption>> {
    let (_, interruption) = scenario(&["-abc"], &['a', 'b', 'c'], &['a']);
    let expected = Ambiguity {
      first:  'a',
      second: 'b',
      rest:   "bc".to_owned(),
    };
    ensure_eq(
      interruption,
      Some(Interruption::Ambiguity(expected)),
      "`-a` is both a flag and an argument",
    )
    .map(drop)
    .map_err(Box::new)
  }

  #[test]
  fn ambiguity_towards_default() -> Compared<Option<Arg>> {
    // AKA unresolved
    let (start, _) = scenario(&["-abc"], &[], &[]);
    let first = start.state.items.first().cloned();
    ensure_eq(first, Some(Arg::Word(OsString::from("-abc"))), "unknown names are kept together")
      .map(drop)
      .map_err(Box::new)
  }
}
