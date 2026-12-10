//
use bpaf::Bpaf;
#[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
#[bpaf(options)]
pub(super) struct Options {
  #[bpaf(argument("VERS"), fallback_with(|| "42".parse()), display_fallback)]
  /// Specify protocol version
  version: usize,
}
