//
use bpaf::Bpaf;
#[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
#[bpaf(options)]
pub(super) struct Options {
  /// Positive decision
  #[bpaf(flag(Decision::Yes, Decision::No))]
  decision: Decision,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub(super) enum Decision {
  Yes,
  No,
}
