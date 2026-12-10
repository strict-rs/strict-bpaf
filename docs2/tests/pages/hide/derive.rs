//
use bpaf::Bpaf;
#[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
#[bpaf(options)]
pub(super) struct Options {
  /// important argument
  #[bpaf(fallback(30))]
  argument: u32,
  /// secret switch
  #[bpaf(hide)]
  switch:   bool,
}
