//
use bpaf::Bpaf;
#[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
#[bpaf(options)]
pub(super) struct Options {
  /// A custom switch
  #[bpaf(short, switch)]
  switch: bool,

  /// Custom number
  #[bpaf(positional("NUM"))]
  argument: usize,
}
