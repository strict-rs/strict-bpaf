//
use bpaf::Bpaf;
#[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
#[bpaf(options("pretty"))] // Given the cargo command is `cargo pretty`.
pub(super) struct Options {
  /// An argument
  argument: usize,
  /// A switch
  #[bpaf(short)]
  switch:   bool,
}
