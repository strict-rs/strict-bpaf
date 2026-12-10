//! Cargo frontend with dynamic completion

use std::ffi::OsString;

pub mod add;
pub mod clean;
pub mod compile;
pub mod metadata;
pub mod opts;
pub mod run;
pub mod shared;
pub mod suggest;
pub mod test;

/// Command line arguments for cargo
pub trait CargoArgs {
  /// Add arguments that tell cargo the same thing
  fn pass_to(&self, args: &mut Vec<OsString>);
}
