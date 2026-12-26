//! Tools to define primitive parsers
//!
//! # Ways to consume data
//!
//! ## Flag
//!
//! - [`flag`](Cx::flag) - a string that consists of two dashes (`--flag`) and a name and a single
//!   dash and a single character (`-f`) created with [`long`](Cx) and [`short`](Cx) respectively.
//!   Depending if this name is present or absent on the command line primitive flag parser produces
//!   one of two values. User can combine several short flags in a single invocation: `-a -b -c` is
//!   the same as `-abc`.
#![cfg_attr(not(doctest), doc = include_str!("../docs2/flag.md"))]
//! ## Required flag
//!
//! Similar to `flag`, but instead of falling back to the second value required flag parser would
//! fail. Mostly useful in combination with other parsers, created with [`req_flag`](Cx::req_flag).
#![cfg_attr(not(doctest), doc = include_str!("../docs2/req_flag.md"))]
//! ## Switch
//!
//! A special case of a flag that gets decoded into a `bool`, mostly serves as a convenient shortcut
//! to `.flag(true, false)`. Created with [`switch`](Cx::switch).
#![cfg_attr(not(doctest), doc = include_str!("../docs2/switch.md"))]
//! ## Argument
//!
//! A short or long `flag` followed by either a space or `=` and then by a string literal.
//! `-f foo`, `--flag bar` or `-o=-` are all valid argument examples. Note, string literal can't
//! start with `-` unless separated from the flag with `=`. For short flags value can follow
//! immediately: `-fbar`.
#![cfg_attr(not(doctest), doc = include_str!("../docs2/argument.md"))]
//! ## Positional
//!
//! A positional argument with no additonal name, for example in `vim main.rs` `main.rs` is a
//! positional argument. Can't start with `-`, created with [`positional`](crate::positional).
#![cfg_attr(not(doctest), doc = include_str!("../docs2/positional.md"))]
//! ## Any
//!
//! Also a positional argument with no additional name, but unlike
//! [`positional`](crate::positional) itself, [`any`](crate::any) isn't restricted to positional
//! looking structure and would consume any items as they appear on a command line. Can be useful to
//! collect anything unused to pass to other applications.
#![cfg_attr(not(doctest), doc = include_str!("../docs2/any_simple.md"))]
#![cfg_attr(not(doctest), doc = include_str!("../docs2/any_literal.md"))]
//! ## Command
//!
//! A command defines a starting point for an independent subparser. Name must be a valid utf8
//! string. For example `cargo build` invokes command `"build"` and after `"build"` `cargo` starts
//! accepting values it won't accept otherwise
#![cfg_attr(not(doctest), doc = include_str!("../docs2/command.md"))]

use std::env;
use std::ffi::OsString;
use std::fmt;
use std::fmt::Display;
use std::iter;
use std::marker::PhantomData;
use std::str::FromStr;

use super::arg::Arg;
use super::args::State;
use super::args::ValueSource;
use super::buffer::Doc;
#[cfg(feature = "autocomplete")]
use super::complete_gen::Complete;
#[cfg(feature = "autocomplete")]
use super::complete_gen::Hints as _;
use super::cx::Cx;
use super::error::Error;
use super::error::Message;
use super::from_os_str::parse_os_str;
use super::info::OptionParser;
use super::item::Item;
use super::item::ShortLong;
use super::meta::Meta;
use super::meta_help::Metavar;
use super::parser::Parser;

/// A named thing used to create [`flag`](Cx::flag), [`switch`](Cx::switch) or [`argument`](Cx::argument)
///
/// # Combinatoric usage
///
/// Named items (`argument`, `flag` and `switch`) can have up to 2 visible names (one short and one
/// long) and multiple hidden short and long aliases if needed. It's also possible to consume items
/// from environment variables using [`env`](Cx). You usually start with [`short`](crate::short) or [`long`](crate::long) function,
/// then apply [`short`](Cx) / [`long`](Cx) / [`env`](Cx) / [`help`](Cx) repeatedly to build a desired set of names then
/// transform it into a parser using `flag`, `switch` or `positional`.
#[cfg_attr(not(doctest), doc = include_str!("../docs2/named_arg_combine.md"))]
/// # Derive usage
///
/// When using derive API it is possible to omit some or all the details:
/// 1. If no naming information is present at all - `bpaf` would use field name as a long name (or a
///    short name if field name consists of a single character)
/// 2. If `short` or `long` annotation is present without an argument - `bpaf` would use first
///    character or a full name as long and short name respectively. It won't try to add implicit
///    long or short name from the previous item.
/// 3. If `short` or `long` annotation is present with an argument - those are values `bpaf` would
///    use instead of the original field name
/// 4. You can specify many `short` and `long` names, any past the first one of each type will
///    become hidden aliases
/// 5. If `env(arg)` annotation is present - in addition to long/short names derived according to
///    rules 1..3 `bpaf` would also parse environment variable `arg` which can be a string literal
///    or an expression.
#[cfg_attr(not(doctest), doc = include_str!("../docs2/named_arg_derive.md"))]
#[derive(Clone, Debug)]
#[doc(hidden)]
pub struct Named {
  /// The identifier this parser was created from. Because it is always present, a `Named` names
  /// at least one thing — the "no short, no long, no env" state simply cannot be represented.
  first:           Name,
  /// Identifiers added later.
  rest:            Vec<Name>,
  /// Help message.
  pub(super) help: Option<Doc>,
}

/// One way to refer to a named parser: a short flag, a long flag, or an environment variable.
#[derive(Copy, Clone, Debug)]
pub(super) enum Name {
  /// `-f`
  Short(char),
  /// `--file`
  Long(&'static str),
  /// `FILE=`
  Env(&'static str),
}

impl From<Name> for Named {
  fn from(first: Name) -> Self {
    Self {
      first,
      rest: Vec::new(),
      help: None,
    }
  }
}

impl Named {
  /// All identifiers, primary first.
  fn names(&self) -> impl Iterator<Item = Name> {
    iter::once(self.first).chain(self.rest.iter().copied())
  }

  /// Short names, the first one is visible
  pub(super) fn shorts(&self) -> impl Iterator<Item = char> {
    self.names().filter_map(|name| match name {
      Name::Short(short) => Some(short),
      Name::Long(_) | Name::Env(_) => None,
    })
  }

  /// Long names, the first one is visible
  pub(super) fn longs(&self) -> impl Iterator<Item = &'static str> {
    self.names().filter_map(|name| match name {
      Name::Long(long) => Some(long),
      Name::Short(_) | Name::Env(_) => None,
    })
  }

  /// Environment variables, the first one is visible
  fn envs(&self) -> impl Iterator<Item = &'static str> {
    self.names().filter_map(|name| match name {
      Name::Env(variable) => Some(variable),
      Name::Short(_) | Name::Long(_) => None,
    })
  }

  /// Name and value of the first environment variable that is set
  fn env_value(&self) -> Option<(&'static str, OsString)> {
    self.envs().find_map(|name| env::var_os(name).map(|word| (name, word)))
  }

  /// Explain that a flag or an argument is missing. Total by construction: when there is no
  /// short/long, `first` is necessarily the env.
  fn missing(&self, args: &State, describe: impl FnOnce(&ShortLong) -> Item) -> Error {
    let name = match self.first {
      Name::Short(short) => self
        .longs()
        .next()
        .map_or(ShortLong::Short(short), |long| ShortLong::Both(short, long)),
      Name::Long(long) => self
        .shorts()
        .next()
        .map_or(ShortLong::Long(long), |short| ShortLong::Both(short, long)),
      Name::Env(variable) => {
        let Some(visible) = ShortLong::of(self) else {
          return Error(Message::NoEnv(variable));
        };
        visible
      }
    };
    Error::missing(args, describe(&name))
  }

  /// Flag with those names
  fn flag_item(&self, name: &ShortLong) -> Item {
    Item::Flag {
      name:   *name,
      help:   self.help.clone(),
      env:    self.envs().next(),
      shorts: self.shorts().collect(),
    }
  }

  /// `adjacent` requires for the argument to be present in the same word as the flag: `-f bar` -
  /// no, `-fbar` or `-f=bar` - yes.
  pub(super) fn matches_arg(&self, arg: &Arg, adjacent: bool) -> bool {
    match *arg {
      Arg::Short(typed, same_word, _) => self.shorts().any(|short| short == typed) && (!adjacent || same_word),
      Arg::Long(ref typed, same_word, _) => self.longs().any(|long| long == typed) && (!adjacent || same_word),
      Arg::Value(_) | Arg::Word(_) | Arg::PosWord(_) => false,
    }
  }
}

/// Item with a help message, [`help`](Cx::help) sets it
#[doc(hidden)]
pub trait Describe {
  /// Help message of the item
  fn help_mut(&mut self) -> &mut Option<Doc>;
}

impl<I: Describe> Cx<I> {
  /// Add a help message to a flag, a switch, an argument, a positional item, [`any`](crate::any), or a command
  ///
  /// `bpaf` converts doc comments and string into help by following those rules:
  /// 1. Everything up to the first blank line is included into a "short" help message
  /// 2. Everything is included into a "long" help message
  /// 3. `bpaf` preserves linebreaks followed by a line that starts with a space
  /// 4. Linebreaks are removed otherwise
  ///
  /// You can pass anything that can be converted into [`Doc`], if you are not using documentation
  /// generation functionality ([`doc`](crate::doc)) this can be `&str`.
  ///
  /// # Flags, switches, and arguments
  #[cfg_attr(not(doctest), doc = include_str!("../docs2/switch_help.md"))]
  /// # Positional items
  #[cfg_attr(not(doctest), doc = include_str!("../docs2/positional.md"))]
  /// # Commands
  ///
  /// `bpaf` uses this description along with the command name in help output so it shouldn't
  /// exceed one or two lines. If `help` isn't specified `bpaf` falls back to [`descr`](OptionParser::descr) from the
  /// inner parser.
  ///
  /// ## Combinatoric usage
  ///
  /// ```rust
  /// # use bpaf::*;
  /// fn inner() -> OptionParser<bool> {
  ///   short('i')
  ///     .help("Mysterious inner switch")
  ///     .switch()
  ///     .to_options()
  ///     .descr("performs an operation")
  /// }
  ///
  /// fn mysterious_parser() -> impl Parser<bool> {
  ///   inner().command("mystery").help("This command performs a mystery operation")
  /// }
  /// ```
  ///
  /// ## Derive usage
  /// `bpaf_derive` uses doc comments for inner parser, no specific options are available. See
  /// [`descr`](OptionParser::descr) for more details
  /// ```rust
  /// # use bpaf::*;
  /// /// This command performs a mystery operation
  /// #[derive(Debug, Clone, Bpaf)]
  /// #[bpaf(command)]
  /// struct Mystery {
  ///   #[bpaf(short)]
  ///   /// Mysterious inner switch
  ///   inner: bool,
  /// }
  /// ```
  ///
  /// ## Example
  /// ```console
  /// $ app --help
  ///     <skip>
  /// Available commands:
  ///     mystery  This command performs a mystery operation
  /// ```
  #[must_use]
  pub fn help<M>(mut self, help: M) -> Self
  where
    M: Into<Doc>,
  {
    *self.0.help_mut() = Some(help.into());
    self
  }
}

impl Describe for Named {
  fn help_mut(&mut self) -> &mut Option<Doc> {
    &mut self.help
  }
}

impl Cx<Named> {
  /// Add a short name to a flag/switch/argument
  #[cfg_attr(not(doctest), doc = include_str!("../docs2/short_long_env.md"))]
  #[must_use]
  pub fn short(mut self, short: char) -> Self {
    self.0.rest.push(Name::Short(short));
    self
  }

  /// Add a long name to a flag/switch/argument
  #[cfg_attr(not(doctest), doc = include_str!("../docs2/short_long_env.md"))]
  #[must_use]
  pub fn long(mut self, long: &'static str) -> Self {
    self.0.rest.push(Name::Long(long));
    self
  }

  /// Environment variable fallback
  ///
  /// If named value isn't present - try to fallback to this environment variable.
  ///
  /// You can specify it multiple times, `bpaf` would use items past the first one as hidden
  /// aliases.
  ///
  /// For [`flag`](Cx::flag) and [`switch`](Cx::switch) environment variable being present gives the same result as the flag
  /// being present, allowing to implement things like `NO_COLOR` variables:
  ///
  /// ```console
  /// $ NO_COLOR=1 app --do-something
  /// ```
  #[cfg_attr(not(doctest), doc = include_str!("../docs2/short_long_env.md"))]
  #[must_use]
  pub fn env(mut self, variable: &'static str) -> Self {
    self.0.rest.push(Name::Env(variable));
    self
  }

  /// Simple boolean flag
  ///
  /// A special case of a [`flag`](Cx::flag) that gets decoded into a `bool`, mostly serves as a convenient
  /// shortcut to `.flag(true, false)`.
  ///
  /// In Derive API bpaf would use `switch` for `bool` fields inside named structs that don't have
  /// other consumer annotations ([`flag`](Cx::flag), [`argument`](Cx::argument), etc).
  #[cfg_attr(not(doctest), doc = include_str!("../docs2/switch.md"))]
  #[must_use]
  pub fn switch(self) -> Cx<Flag<bool>> {
    self.flag(true, false)
  }

  /// Flag with custom present/absent values
  ///
  /// More generic version of [`switch`](Cx::switch) that can use arbitrary type instead of [`bool`].
  #[cfg_attr(not(doctest), doc = include_str!("../docs2/flag.md"))]
  #[must_use]
  pub fn flag<T>(self, present: T, absent: T) -> Cx<Flag<T>>
  where
    T: Clone + 'static,
  {
    Cx(Flag {
      present,
      absent: Some(absent),
      named: self.0,
    })
  }

  /// Required flag with custom value
  ///
  /// Similar to [`flag`](Cx::flag) takes no option arguments, but would only succeed if user specifies its
  /// name on a command line. Works best in combination with other parsers.
  ///
  /// In derive style API `bpaf` would transform field-less enum variants into a parser that
  /// accepts one of it's variant names as `req_flag`. Additionally `bpaf` handles `()` fields as
  /// `req_flag`.
  #[cfg_attr(not(doctest), doc = include_str!("../docs2/req_flag.md"))]
  #[must_use]
  pub fn req_flag<T>(self, present: T) -> Cx<Flag<T>>
  where
    T: Clone + 'static,
  {
    Cx(Flag {
      present,
      absent: None,
      named: self.0,
    })
  }

  /// Argument
  ///
  /// A short (`-a`) or long (`--name`) name followed by  either a space or `=` and then by a
  /// string literal.  `-f foo`, `--flag bar` or `-o=-` are all valid argument examples. Note,
  /// string literal can't start with `-` unless separated from the flag with `=`. For short flags
  /// value can follow immediately: `-fbar`.
  ///
  /// When using combinatoring API you can specify the type with turbofish, for parsing types
  /// that don't implement [`FromStr`] you can use consume a `String`/`OsString` first and parse
  /// it by hands.
  ///
  /// For `metavar` value you should pick something short and descriptive about the parameter,
  /// usually in capital letters. For example for an abstract file parameter it could be `"FILE"`,
  /// for a username - `"USER"`, etc.
  #[cfg_attr(not(doctest), doc = include_str!("../docs2/argument.md"))]
  /// You can further restrict it using [`adjacent`](Cx)
  #[must_use]
  pub fn argument<T>(self, metavar: &'static str) -> Cx<Argument<T>>
  where
    T: FromStr + 'static,
  {
    Cx(Typed {
      word: NamedWord {
        named: self.0,
        metavar,
        adjacent: false,
      },
      ty:   PhantomData,
    })
  }
}

/// Parser for a subcommand, created with [`command`](OptionParser::command), implements parser for
/// the inner structure, gives access to [`help`](Cx).
#[doc(hidden)]
#[derive(Debug)]
pub struct Command<T> {
  /// Primary name
  name:      &'static str,
  /// Hidden aliases
  longs:     Vec<&'static str>,
  /// Short aliases, the first one is visible
  shorts:    Vec<char>,
  /// short help!
  help:      Option<Doc>,
  /// Parser for everything after the name
  subparser: OptionParser<T>,
  /// Leave unexpected items to the parsers outside
  adjacent:  bool,
}

impl<T> Describe for Command<T> {
  fn help_mut(&mut self) -> &mut Option<Doc> {
    &mut self.help
  }
}

impl<P> Cx<Command<P>> {
  /// Add a custom short alias for a command
  ///
  /// Behavior is similar to [`short`](Cx), only first short name is visible.
  #[must_use]
  pub fn short(mut self, short: char) -> Self {
    self.0.shorts.push(short);
    self
  }

  /// Add a custom hidden long alias for a command
  ///
  /// Behavior is similar to [`long`](Cx), but since you had to specify the first long name when
  /// making the command - this one becomes a hidden alias.
  #[must_use]
  pub fn long(mut self, long: &'static str) -> Self {
    self.0.longs.push(long);
    self
  }

  /// Allow for the command to succeed even if there are non consumed items present
  ///
  /// Normally a subcommand parser should handle the rest of the unconsumed elements thus allowing
  /// only "vertical" chaining of commands. `adjacent` modifier lets command parser to succeed if
  /// there are leftovers for as long as all comsumed items form a single adjacent block. This
  /// opens possibilities to chain commands sequentially.
  ///
  /// Let's consider two examples with consumed items marked in bold :
  ///
  /// - <code>**cmd** **-a** -b **-c** -d</code>
  /// - <code>**cmd** **-a** **-c** -b -d</code>
  ///
  /// In the first example `-b` breaks the adjacency for all the consumed items so parsing will
  /// fail, while here in the second one the name and all the consumed items are adjacent to each
  /// other so parsing will succeed.
  #[cfg_attr(not(doctest), doc = include_str!("../docs2/adjacent_command.md"))]
  #[must_use]
  pub const fn adjacent(mut self) -> Self {
    self.0.adjacent = true;
    self
  }
}

impl<T> Parser<T> for Command<T> {
  fn eval(&self, args: &mut State) -> Result<T, Error> {
    if !self.take_name(args) {
      #[cfg(feature = "autocomplete")]
      args.push_command(self.name, self.shorts.first().copied(), self.help.as_ref());
      return Err(Error::missing(args, self.item()));
    }

    #[cfg(feature = "autocomplete")]
    if args.touching_last_remove() {
      // in completion mode prefer to autocomplete the command name vs going inside the
      // parser
      let _existing: Option<Vec<_>> = args.comp_mut().map(Complete::take_comps);
      args.push_command(self.name, self.shorts.first().copied(), self.help.as_ref());
      return Err(Error(Message::Missing(Vec::new())));
    }

    if let Some(current) = args.current_index() {
      args.set_scope(current..args.scope().end);
    }
    args.path.push(self.name.to_owned());
    if self.adjacent {
      self.eval_adjacent(args)
    } else {
      self
        .subparser
        .run_subparser(args)
        .map_err(|failure| Error(Message::ParseFailure(failure)))
    }
  }

  fn meta(&self) -> Meta {
    Meta::from(self.item())
  }
}

impl<T> Command<T> {
  /// Make a command, use description of the parser as a help message
  #[allow(
    clippy::single_call_fn,
    reason = "a new command takes its help from the parser it wraps, which has to be read before the parser moves in"
  )]
  pub(super) fn new(name: &'static str, subparser: OptionParser<T>) -> Self {
    Self {
      name,
      longs: Vec::new(),
      shorts: Vec::new(),
      help: subparser.short_descr(),
      subparser,
      adjacent: false,
    }
  }

  /// Consume the name of a command or one of its aliases
  fn take_name(&self, args: &mut State) -> bool {
    args.take_cmd(self.name)
      || self.longs.iter().any(|long| args.take_cmd(long))
      || self.shorts.iter().any(|short| args.take_cmd(short.encode_utf8(&mut [0; 4])))
  }

  /// Run the parser of a command, leave everything it doesn't need to the parsers outside
  fn eval_adjacent(&self, args: &mut State) -> Result<T, Error> {
    let mut original = args.clone();

    // narrow down the scope to adjacently available elements
    args.set_scope(args.adjacently_available_from(args.scope().start.saturating_add(1)));
    let failure = match self.subparser.run_subparser(args) {
      Ok(parsed) => {
        args.set_scope(original.scope());
        return Ok(parsed);
      }
      Err(failure) => failure,
    };

    if let Some(narrow) = args.adjacent_scope(&original) {
      let available = args.scope();
      original.set_scope(narrow);
      if let Ok(parsed) = self.subparser.run_subparser(&mut original) {
        original.set_scope(available);
        *args = original;
        return Ok(parsed);
      }
    }
    Err(Error(Message::ParseFailure(failure)))
  }

  /// Description of the command
  fn item(&self) -> Item {
    Item::Command {
      name:  self.name,
      short: self.shorts.first().copied(),
      help:  self.help.clone(),
      meta:  Box::new(self.subparser.inner.meta()),
      info:  Box::new(self.subparser.info.clone()),
    }
  }
}

/// Parser for a named switch, created with [`flag`](Cx::flag) or [`switch`](Cx::switch)
#[derive(Clone, Debug)]
#[doc(hidden)]
pub struct Flag<T> {
  /// Value for a flag that is present
  present: T,
  /// Value for a flag that is absent, required flags don't have it
  absent:  Option<T>,
  /// Names and help
  named:   Named,
}

impl<T: Clone + 'static> Parser<T> for Flag<T> {
  fn eval(&self, args: &mut State) -> Result<T, Error> {
    if args.take_flag(&self.named) || self.named.env_value().is_some() {
      #[cfg(feature = "autocomplete")]
      if args.touching_last_remove() {
        args.push_flag(&self.named);
      }
      return Ok(self.present.clone());
    }
    #[cfg(feature = "autocomplete")]
    args.push_flag(&self.named);
    self
      .absent
      .clone()
      .ok_or_else(|| self.named.missing(args, |name| self.named.flag_item(name)))
  }

  fn meta(&self) -> Meta {
    ShortLong::of(&self.named).map_or(Meta::Skip, |name| self.named.flag_item(&name).required(self.absent.is_none()))
  }
}

impl<T> Describe for Flag<T> {
  fn help_mut(&mut self) -> &mut Option<Doc> {
    &mut self.named.help
  }
}

/// Item that takes a single word from the arguments
#[doc(hidden)]
pub trait TakeWord {
  /// Take the word
  fn take_word(&self, args: &mut State) -> Result<OsString, Error>;

  /// Structure of the item
  fn word_meta(&self) -> Meta;
}

/// Parser that converts the word an item takes into `T`
#[derive(Clone, Debug)]
#[doc(hidden)]
pub struct Typed<W, T> {
  /// Item that takes the word
  word: W,
  /// Type of the value
  ty:   PhantomData<T>,
}

impl<W: Describe, T> Describe for Typed<W, T> {
  fn help_mut(&mut self) -> &mut Option<Doc> {
    self.word.help_mut()
  }
}

impl<W, T> Parser<T> for Typed<W, T>
where
  W: TakeWord,
  T: FromStr + 'static,
  <T as FromStr>::Err: Display,
{
  fn eval(&self, args: &mut State) -> Result<T, Error> {
    let os = self.word.take_word(args)?;
    parse_os_str(os).map_err(|error| Error(Message::ParseFailed(args.current, error)))
  }

  fn meta(&self) -> Meta {
    self.word.word_meta()
  }
}

/// Parser for a named argument, created with [`argument`](Cx::argument).
#[doc(hidden)]
pub type Argument<T> = Typed<NamedWord, T>;

/// Value of a named argument
#[derive(Clone, Debug)]
#[doc(hidden)]
pub struct NamedWord {
  /// Names and help
  named:    Named,
  /// Placeholder for the value
  metavar:  &'static str,
  /// Value must be in the same word
  adjacent: bool,
}

impl Describe for NamedWord {
  fn help_mut(&mut self) -> &mut Option<Doc> {
    &mut self.named.help
  }
}

impl<T> Cx<Argument<T>> {
  /// Restrict parsed arguments to have both flag and a value in the same word:
  ///
  /// In other words an adjacent-restricted argument would accept `--flag=value` or `-fbar` but
  /// not `--flag value`. Note, this is different from [`adjacent`](Cx), just plays a similar role.
  ///
  /// Should allow to parse some of the more unusual things
  #[cfg_attr(not(doctest), doc = include_str!("../docs2/adjacent_argument.md"))]
  #[must_use]
  pub const fn adjacent(mut self) -> Self {
    self.0.word.adjacent = true;
    self
  }
}

impl NamedWord {
  /// Argument with those names
  fn item(&self, name: &ShortLong) -> Item {
    Item::Argument {
      name:    *name,
      metavar: Metavar(self.metavar),
      env:     self.named.envs().next(),
      help:    self.named.help.clone(),
      shorts:  self.named.shorts().collect(),
    }
  }
}

impl TakeWord for NamedWord {
  /// Consume a value from a command line or an environment variable
  fn take_word(&self, args: &mut State) -> Result<OsString, Error> {
    let taken = args.take_arg(&self.named, self.adjacent, Metavar(self.metavar));
    #[cfg(feature = "autocomplete")]
    if !matches!(taken, Ok(Some(_))) {
      args.push_argument(&self.named, self.metavar);
    } else if args.touching_last_remove() {
      args.push_metavar(self.metavar, self.named.help.as_ref(), true);
    } else {
      // there's something else to complete
    }
    // an argument without a value is an error even if there's an environment variable
    if let Some(word) = taken? {
      return Ok(word);
    }
    let (name, word) = self
      .named
      .env_value()
      .ok_or_else(|| self.named.missing(args, |name| self.item(name)))?;
    args.current = Some(ValueSource::Environment(name));
    Ok(word)
  }

  fn word_meta(&self) -> Meta {
    ShortLong::of(&self.named).map_or(Meta::Skip, |name| Meta::from(self.item(&name)))
  }
}

/// Parse a positional item, created with [`positional`](crate::positional)
///
/// You can add extra information to positional parsers with [`help`](Cx::help), [`strict`](Cx::strict), or [`non_strict`](Cx::non_strict) on
/// this struct.
#[doc(hidden)]
pub type Positional<T> = Typed<PositionalWord, T>;

/// Positional item
#[derive(Clone, Debug)]
#[doc(hidden)]
pub struct PositionalWord {
  /// Placeholder for the value
  metavar:  &'static str,
  /// Help message
  help:     Option<Doc>,
  /// Restriction relative to `--`
  position: Position,
}

impl Describe for PositionalWord {
  fn help_mut(&mut self) -> &mut Option<Doc> {
    &mut self.help
  }
}

/// Position of an item relative to `--`
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Position {
  /// Doesn't matter
  Unrestricted,
  /// On the right side
  Strict,
  /// On the left side
  NonStrict,
}

impl<T> Cx<Positional<T>> {
  /// Changes positional parser to be a "strict" positional
  ///
  /// Usually positional items can appear anywhere on a command line:
  /// ```console
  /// $ ls -d bpaf
  /// $ ls bpaf -d
  /// ```
  /// here `ls` takes a positional item `bpaf` and a flag `-d`
  ///
  /// But in some cases it might be useful to have a stricter separation between positonal items
  /// and flags, such as passing arguments to a subprocess:
  /// ```console
  /// $ cargo run --example basic -- --help
  /// ```
  ///
  /// here `cargo` takes a `--help` as a positional item and passes it to the example
  ///
  /// `bpaf` allows to require user to pass `--` for positional items with `strict` annotation.
  /// `bpaf` would display such positional elements differently in usage line as well.
  #[cfg_attr(not(doctest), doc = include_str!("../docs2/positional_strict.md"))]
  #[must_use]
  pub const fn strict(mut self) -> Self {
    self.0.word.position = Position::Strict;
    self
  }

  /// Changes positional parser to be a "not strict" positional
  ///
  /// Ensures the parser always rejects "strict" positions to the right of the separator, `--`.
  /// Essentially the inverse operation to [`strict`](Cx::strict), which can be used to ensure adjacent strict
  /// and nonstrict args never conflict with eachother.
  #[must_use]
  pub const fn non_strict(mut self) -> Self {
    self.0.word.position = Position::NonStrict;
    self
  }
}

impl<T> Positional<T> {
  /// Positional item without any restrictions
  #[allow(
    clippy::single_call_fn,
    reason = "restrictions of a positional item can only be changed through the builder, so it starts without any"
  )]
  pub(super) const fn new(metavar: &'static str) -> Self {
    Self {
      word: PositionalWord {
        metavar,
        help: None,
        position: Position::Unrestricted,
      },
      ty:   PhantomData,
    }
  }
}

impl PositionalWord {
  /// Suggest a positional item unless there's one already
  #[cfg(feature = "autocomplete")]
  fn suggest(&self, args: &mut State) {
    if !args.check_no_pos_ahead() {
      args.push_metavar(self.metavar, self.help.as_ref(), false);
      args.set_no_pos_ahead();
    }
  }
}

impl TakeWord for PositionalWord {
  /// Consume the first positional item, it must be on the right side of `--`
  fn take_word(&self, args: &mut State) -> Result<OsString, Error> {
    let metavar = Metavar(self.metavar);
    let taken = args.take_positional_word(metavar);
    match (&taken, self.position) {
      (&Ok((false, _)), Position::Strict) => {
        #[cfg(feature = "autocomplete")]
        args.push_pos_sep();
        return Err(Error(Message::StrictPos(metavar)));
      }
      (&Ok((true, _)), Position::NonStrict) => return Err(Error(Message::NonStrictPos(metavar))),
      _ => {}
    }
    #[cfg(feature = "autocomplete")]
    if taken.is_err() || args.touching_last_remove() {
      self.suggest(args);
    }
    taken.map(|(_strict, word)| word)
  }

  fn word_meta(&self) -> Meta {
    let meta = Meta::from(Item::Positional {
      metavar: Metavar(self.metavar),
      help:    self.help.clone(),
    });
    if self.position == Position::Strict {
      Meta::Strict(Box::new(meta))
    } else {
      meta
    }
  }
}

/// Consume an arbitrary value that satisfies a condition, created with [`any`](crate::any), implements
/// [`anywhere`](Cx::anywhere).
#[doc(hidden)]
pub struct Anything<T> {
  /// Placeholder for the value
  pub(super) metavar:  Doc,
  /// Help message
  pub(super) help:     Option<Doc>,
  /// Function that parses a value or rejects it
  pub(super) check:    Box<dyn Fn(OsString) -> Option<T>>,
  /// Look past the first item
  pub(super) anywhere: bool,
}

impl<T> fmt::Debug for Anything<T> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("Anything")
      .field("metavar", &self.metavar)
      .field("help", &self.help)
      .field("anywhere", &self.anywhere)
      .finish_non_exhaustive()
  }
}

impl<T> Anything<T> {
  /// Description of the item
  fn item(&self) -> Item {
    Item::Any {
      metavar:  self.metavar.clone(),
      help:     self.help.clone(),
      anywhere: self.anywhere,
    }
  }
}

impl<T> Describe for Anything<T> {
  fn help_mut(&mut self) -> &mut Option<Doc> {
    &mut self.help
  }
}

impl<T> Cx<Anything<T>> {
  /// Replace metavar with a custom value See examples in [`any`](crate::any)
  #[must_use]
  pub fn metavar<M: Into<Doc>>(mut self, metavar: M) -> Self {
    self.0.metavar = metavar.into();
    self
  }

  /// Try to apply the parser to each unconsumed element instead of just the front one
  ///
  /// By default `any` tries to parse just the front unconsumed item behaving similar to
  /// [`positional`](crate::positional) parser, `anywhere` changes it so it applies to every unconsumed item, similar
  /// to argument parser.
  ///
  /// See examples in [`any`](crate::any)
  #[must_use]
  pub const fn anywhere(mut self) -> Self {
    self.0.anywhere = true;
    self
  }
}

impl<T> Parser<T> for Anything<T> {
  fn eval(&self, args: &mut State) -> Result<T, Error> {
    let candidates = if self.anywhere { usize::MAX } else { 1 };
    let found = args.items_iter().take(candidates).find_map(|(ix, arg)| {
      let with_value = matches!(*arg, Arg::Short(_, true, _) | Arg::Long(_, true, _));
      Some((ix, with_value, (self.check)(arg.os_str().to_owned())?))
    });
    let Some((ix, with_value, parsed)) = found else {
      return Err(Error::missing(args, self.item()));
    };
    args.remove(ix);
    if with_value {
      args.remove(ix.saturating_add(1));
    }
    Ok(parsed)
  }

  fn meta(&self) -> Meta {
    Meta::from(self.item())
  }
}
