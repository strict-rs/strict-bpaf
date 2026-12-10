//! A single command line argument and the rules for splitting it.

use std::ffi::OsStr;
use std::ffi::OsString;
use std::fmt;
#[cfg(unix)]
use std::os::unix::ffi::OsStrExt as _;
#[cfg(windows)]
use std::os::windows::ffi::OsStrExt as _;
#[cfg(windows)]
use std::os::windows::ffi::OsStringExt as _;

/// Preprocessed command line argument
///
/// [`OsString`] in `Short` and `Long` is the original command line item, used for errors.
#[derive(Debug, Clone, Eq, PartialEq)]
pub(super) enum Arg {
  /// short flag: `-f`
  ///
  /// `bool` tells if the next item came from the same word: `-f=val` or `-fval`
  Short(char, bool, OsString),

  /// long flag: `--flag`
  ///
  /// `bool` tells if the next item came from the same word: `--key=val`
  Long(String, bool, OsString),

  /// "val" part of `--key=val`, `-k=val` or `-kval`
  Value(OsString),

  /// separate word that can be command, positional or a separate argument to a flag
  ///
  /// Can start with `-` or `--`, doesn't have to be valid utf8
  ///
  /// `hello`
  Word(OsString),

  /// separate word that goes after `--`, strictly positional
  ///
  /// Can start with `-` or `--`, doesn't have to be valid utf8
  PosWord(OsString),
}

impl Arg {
  /// Original text of the argument. Empty for every short flag but the first one in `-abc`.
  pub(super) fn os_str(&self) -> &OsStr {
    match *self {
      Self::Short(_, _, ref text) | Self::Long(_, _, ref text) | Self::Value(ref text) | Self::Word(ref text) | Self::PosWord(ref text) => {
        text
      }
    }
  }

  /// Are both of those the same named flag?
  pub(super) fn same_name(&self, other: &Self) -> bool {
    matches!(*self, Self::Short(..) | Self::Long(..))
      && matches!(*other, Self::Short(..) | Self::Long(..))
      && self.to_string() == other.to_string()
  }
}

impl fmt::Display for Arg {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match *self {
      Self::Short(name, ..) => write!(f, "-{name}"),
      Self::Long(ref name, ..) => write!(f, "--{name}"),
      Self::Value(ref text) | Self::Word(ref text) | Self::PosWord(ref text) => write!(f, "{}", text.to_string_lossy()),
    }
  }
}

/// Command line argument that starts with a dash
#[derive(Debug, Eq, PartialEq)]
pub(super) enum Dashed {
  /// `-f` and `-fbar`, but also `-vvvvv`. Only the parser can tell the last two apart.
  Short(String),
  /// `-f=bar`. `-fbar=baz` is split into `f` and `bar=baz`.
  ShortValue(char, OsString),
  /// `--key` and `--key=val`
  Long(String, Option<OsString>),
}

/// Parts of a dashed argument before its name is decoded
#[derive(Debug, Clone, Copy)]
enum Units<'a, Unit> {
  /// Everything after a single dash.
  Short(&'a [Unit]),
  /// The first unit after a single dash and the value.
  ShortValue(&'a [Unit], &'a [Unit]),
  /// Name after two dashes and an optional value.
  Long(&'a [Unit], Option<&'a [Unit]>),
}

/// Split the units of an [`OsStr`]: bytes on unix and possibly invalid utf16 on windows
///
/// Dashes and equals signs are ascii in both encodings, so it's safe to look for them literally.
/// This probably means not supporting dashes with diacritics, but that's okay.
#[allow(
  clippy::single_call_fn,
  reason = "the splitting rules are shared by every platform, while each build compiles only the encoding of its own"
)]
fn split_units<Unit>(units: &[Unit]) -> Option<Units<'_, Unit>>
where
  Unit: Copy + PartialEq + From<u8>,
{
  let dash = Unit::from(b'-');
  let equals = Unit::from(b'=');

  let (&first, after_dash) = units.split_first()?;
  if first != dash {
    return None;
  }
  // the second unit is either another dash or the start of a short name, whatever it is
  let (&second, tail) = after_dash.split_first()?;
  let separator = tail.iter().position(|unit| *unit == equals);
  if second == dash {
    let Some(name_end) = separator else {
      return (!tail.is_empty()).then_some(Units::Long(tail, None));
    };
    let (name, with_separator) = tail.split_at_checked(name_end)?;
    return Some(Units::Long(name, with_separator.get(1..)));
  }
  match separator {
    None => Some(Units::Short(after_dash)),
    Some(0) => Some(Units::ShortValue(after_dash.get(..1)?, tail.get(1..)?)),
    Some(_) => Some(Units::ShortValue(after_dash.get(..1)?, tail)),
  }
}

/// Split an encoded argument and decode its parts. The name must be valid utf8, the value can be
/// anything `os_string` accepts.
#[allow(
  clippy::single_call_fn,
  reason = "decoding is written once for all the platforms, the second caller exists only in tests and on uncommon systems"
)]
fn decode<Unit>(encoded: &[Unit], os_string: impl Fn(&[Unit]) -> Option<OsString>) -> Option<Dashed>
where
  Unit: Copy + PartialEq + From<u8>,
{
  let name = |units: &[Unit]| os_string(units)?.into_string().ok();
  match split_units(encoded)? {
    Units::Short(short) => name(short).map(Dashed::Short),
    Units::ShortValue(short, body) => Some(Dashed::ShortValue(name(short)?.chars().next()?, os_string(body)?)),
    Units::Long(long, None) => Some(Dashed::Long(name(long)?, None)),
    Units::Long(long, Some(body)) => Some(Dashed::Long(name(long)?, Some(os_string(body)?))),
  }
}

/// Split a possibly non-utf8 argument such as `--name=value`, `None` if it is not a flag
#[allow(
  clippy::single_call_fn,
  reason = "there's a version of this function for every family of operating systems, selected at compile time"
)]
#[cfg(unix)]
pub(super) fn split_os_argument(input: &OsStr) -> Option<Dashed> {
  decode(input.as_bytes(), |units| Some(OsStr::from_bytes(units).to_owned()))
}

/// Split a possibly non-utf16 argument such as `--name=value`, `None` if it is not a flag
#[cfg(windows)]
pub(super) fn split_os_argument(input: &OsStr) -> Option<Dashed> {
  let wide = input.encode_wide().collect::<Vec<_>>();
  decode(&wide, |units| Some(OsString::from_wide(units)))
}

/// Split an argument such as `--name=value`, `None` if it is not a flag or not valid utf8
#[cfg(not(any(unix, windows)))]
pub(super) fn split_os_argument(input: &OsStr) -> Option<Dashed> {
  split_utf8_argument(input)
}

/// Similar to [`split_os_argument`] but only works for utf8 values, used on OSes other than windows
/// and unix
#[cfg(any(not(any(unix, windows)), test))]
fn split_utf8_argument(input: &OsStr) -> Option<Dashed> {
  decode(input.to_str()?.as_bytes(), |bytes| str::from_utf8(bytes).ok().map(OsString::from))
}

#[cfg(test)]
mod tests {
  use std::ffi::OsStr;
  use std::ffi::OsString;

  use strict_test_support::ComparisonFailure;
  use strict_test_support::ensure_eq;

  use super::Dashed;
  use super::split_os_argument;
  use super::split_utf8_argument;

  /// Outcome of splitting an argument.
  type SplitCheck = Result<(), ComparisonFailure<Option<Dashed>, Option<Dashed>>>;

  /// Short name, long name, and a long name outside of ascii.
  const NAMES: [(&str, &str); 3] = [("-", "f"), ("--", "foo"), ("--", "\u{53e3}\u{6c34}\u{9e21}")];

  /// Split `{dashes}{name}={value}` and require the same parts back.
  fn ensure_round_trip(split: impl Fn(&OsStr) -> Option<Dashed>, dashes: &str, name: &str, text: &OsStr) -> SplitCheck {
    let mut argument = OsString::from(format!("{dashes}{name}="));
    argument.push(text);
    let expected = if dashes == "-" {
      name.chars().next().map(|letter| Dashed::ShortValue(letter, text.to_owned()))
    } else {
      Some(Dashed::Long(name.to_owned(), Some(text.to_owned())))
    };
    ensure_eq(split(&argument), expected, "the argument splits into its parts").map(drop)
  }

  /// Text that is not valid unicode on this platform.
  #[cfg(unix)]
  #[allow(
    clippy::single_call_fn,
    reason = "unix text is bytes, so the invalid part is a letter cut off after its first byte"
  )]
  fn invalid_text() -> OsString {
    use std::os::unix::ffi::OsStringExt as _;
    OsString::from_vec(vec![0x66, 0x6f, 0xd8, 0x6f])
  }

  /// Text that is not valid unicode on this platform.
  #[cfg(windows)]
  #[allow(
    clippy::single_call_fn,
    reason = "windows text is 16 bit units, so the invalid part is half of a surrogate pair"
  )]
  fn invalid_text() -> OsString {
    use std::os::windows::ffi::OsStringExt as _;
    OsString::from_wide(&[0x0066, 0x006f, 0xd800, 0x006f])
  }

  #[test]
  #[cfg(any(windows, unix))]
  fn wtf_shenanigans_1() -> SplitCheck {
    let text = invalid_text();
    for (dashes, name) in NAMES {
      ensure_round_trip(split_os_argument, dashes, name, &text)?;
    }
    Ok(())
  }

  #[test]
  fn wtf_shenanigans_2() -> SplitCheck {
    let text = OsString::from("\u{53e3}\u{6c34}\u{9e21}");
    for (dashes, name) in NAMES {
      ensure_round_trip(split_os_argument, dashes, name, &text)?;
      ensure_round_trip(split_utf8_argument, dashes, name, &text)?;
    }
    Ok(())
  }

  #[test]
  fn fallback_with_strange_args_produces_same_results() -> SplitCheck {
    let argument = OsString::from("-Obits=2048");
    let expected = || Some(Dashed::ShortValue('O', OsString::from("bits=2048")));
    ensure_eq(split_os_argument(&argument), expected(), "the value keeps its own separator").map(drop)?;
    ensure_eq(split_utf8_argument(&argument), expected(), "the fallback agrees").map(drop)
  }

  #[test]
  fn words_without_a_name_are_not_flags() -> SplitCheck {
    for word in ["", "-", "--", "word", "a=b"] {
      ensure_eq(split_os_argument(OsStr::new(word)), None, "there is no name to split off").map(drop)?;
    }
    Ok(())
  }
}
