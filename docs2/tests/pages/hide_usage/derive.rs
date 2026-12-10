//
use bpaf::Bpaf;
#[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
#[bpaf(options)]
pub(super) struct Options {
  /// important argument
  #[bpaf(fallback(30))]
  argument: u32,
  /// not that important switch
  #[bpaf(hide_usage)]
  switch:   bool,
}
