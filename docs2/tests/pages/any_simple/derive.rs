//
use std::ffi::OsString;

//
use bpaf::Bpaf;
#[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
#[bpaf(options)]
pub(super) struct Options {
  #[bpaf(short, long)]
  /// Engage the turbo mode
  turbo: bool,
  #[bpaf(any("REST", |word: OsString| (word != "--help").then_some(word)), many)]
  /// app will pass anything unused to a child process
  rest:  Vec<OsString>,
}
