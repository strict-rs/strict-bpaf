//
use bpaf::Bpaf;
#[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
#[bpaf(options)]
pub(super) struct Options {
  #[bpaf(short, long, argument("SPEC"), adjacent)]
  /// Package to use
  package: String,
}
