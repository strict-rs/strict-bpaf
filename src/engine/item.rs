//! Primitive items a parser can consume.

use std::fmt;

use super::buffer::Doc;
use super::info::Info;
use super::meta::Meta;
use super::meta_help::Metavar;
use super::params::Named;

/// A primitive item a parser can consume
#[doc(hidden)]
#[derive(Clone, Debug)]
pub enum Item {
  /// Anything that satisfies a user defined condition
  Any {
    /// Placeholder shown in help
    metavar:  Doc,
    /// used by any, moves it from positionals into arguments
    anywhere: bool,
    /// Help message
    help:     Option<Doc>,
  },
  /// Positional item, consumed from the the front of the arguments
  /// `<FILE>`
  Positional {
    /// Placeholder shown in help
    metavar: Metavar,
    /// Help message
    help:    Option<Doc>,
  },
  /// Command name, followed by everything the command consumes
  Command {
    /// Primary name
    name:  &'static str,
    /// Visible short alias
    short: Option<char>,
    /// Short help message
    help:  Option<Doc>,
    /// Parser of the command
    meta:  Box<Meta>,
    /// Documentation of the command
    info:  Box<Info>,
  },
  /// short or long name, consumed anywhere
  /// -f
  /// --file
  Flag {
    /// Visible names
    name:   ShortLong,
    /// used for disambiguation
    shorts: Vec<char>,
    /// Environment variable to use as a fallback
    env:    Option<&'static str>,
    /// Help message
    help:   Option<Doc>,
  },
  /// Short or long name followed by a value, consumed anywhere
  /// `-f <VAL>`
  /// `--file <VAL>`
  Argument {
    /// Visible names
    name:    ShortLong,
    /// used for disambiguation
    shorts:  Vec<char>,
    /// Placeholder shown in help
    metavar: Metavar,
    /// Environment variable to use as a fallback
    env:     Option<&'static str>,
    /// Help message
    help:    Option<Doc>,
  },
}

impl Item {
  /// Is this consumed by position as opposed to by name?
  pub(super) const fn is_pos(&self) -> bool {
    match *self {
      Self::Any {
        anywhere, ..
      } => !anywhere,
      Self::Positional {
        ..
      }
      | Self::Command {
        ..
      } => true,
      Self::Flag {
        ..
      }
      | Self::Argument {
        ..
      } => false,
    }
  }

  /// Number of arguments the item takes: an argument consists of a name and a value
  pub(super) const fn width(&self) -> usize {
    if matches!(*self, Self::Argument { .. }) { 2 } else { 1 }
  }

  /// Normalize name inside [`ShortLong`] into either short or long
  pub(super) const fn normalize(&mut self, short: bool) {
    match *self {
      Self::Positional {
        ..
      }
      | Self::Command {
        ..
      }
      | Self::Any {
        ..
      } => {}
      Self::Flag {
        ref mut name, ..
      }
      | Self::Argument {
        ref mut name, ..
      } => *name = name.normalized(short),
    }
  }

  /// Wrap into optional meta unless the item is required
  pub(super) fn required(self, required: bool) -> Meta {
    let meta = Meta::from(self);
    if required { meta } else { Meta::Optional(Box::new(meta)) }
  }
}

/// Visible names of a flag or an argument
#[doc(hidden)]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum ShortLong {
  /// `-f`
  Short(char),
  /// `--file`
  Long(&'static str),
  /// `-f` and `--file`
  Both(char, &'static str),
}

/// A single name with dashes, prefer a long one
impl fmt::Display for ShortLong {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match *self {
      Self::Short(short) => write!(f, "-{short}"),
      Self::Long(long) | Self::Both(_, long) => write!(f, "--{long}"),
    }
  }
}

impl ShortLong {
  /// Long name, if there's one
  pub(super) const fn as_long(self) -> Option<&'static str> {
    match self {
      Self::Long(long) | Self::Both(_, long) => Some(long),
      Self::Short(_) => None,
    }
  }

  /// Short name, if there's one
  pub(super) const fn as_short(self) -> Option<char> {
    match self {
      Self::Short(short) | Self::Both(short, _) => Some(short),
      Self::Long(_) => None,
    }
  }

  /// Is it what user typed, including dashes?
  pub(super) fn matches(self, typed: &str) -> bool {
    let short_matches = |short: char| typed.strip_prefix('-').and_then(|name| name.strip_prefix(short)) == Some("");
    self.as_short().is_some_and(short_matches) || self.as_long().is_some_and(|long| typed.strip_prefix("--") == Some(long))
  }

  /// Changes [`ShortLong::Both`] variant into either short or long, leaves both `Short` and `Long`
  /// untouched
  const fn normalized(self, short: bool) -> Self {
    match self {
      Self::Both(name, _) if short => Self::Short(name),
      Self::Both(_, name) => Self::Long(name),
      Self::Short(_) | Self::Long(_) => self,
    }
  }

  /// Visible names, `None` if this is only an environment variable
  pub(super) fn of(named: &Named) -> Option<Self> {
    match (named.shorts().next(), named.longs().next()) {
      (None, None) => None,
      (None, Some(long)) => Some(Self::Long(long)),
      (Some(short), None) => Some(Self::Short(short)),
      (Some(short), Some(long)) => Some(Self::Both(short, long)),
    }
  }
}
