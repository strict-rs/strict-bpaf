//! Conversion of command line values into user types.

use std::any::Any;
use std::ffi::OsString;
use std::fmt::Display;
use std::path::PathBuf;
use std::str::FromStr;

/// Return `original` unchanged when `To` is its type.
fn same_type<From: 'static, To: 'static>(original: From) -> Option<To> {
  let mut slot = Some(original);
  let any: &mut dyn Any = &mut slot;
  any.downcast_mut::<Option<To>>()?.take()
}

/// Parse a value with [`FromStr`]. [`OsString`] and [`PathBuf`] don't have to be valid utf8.
pub(super) fn parse_os_str<T>(os: OsString) -> Result<T, String>
where
  T: FromStr + 'static,
  <T as FromStr>::Err: Display,
{
  if let Some(text) = os.to_str() {
    return T::from_str(text).map_err(|error| error.to_string());
  }
  let invalid = format!("{} is not a valid utf8", os.to_string_lossy());
  same_type(os.clone()).or_else(|| same_type(PathBuf::from(os))).ok_or(invalid)
}
