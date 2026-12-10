use bpaf::Bpaf;

#[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
#[bpaf(options)]
pub(super) struct Options {
  /// A custom switch
  switch: bool,

  /// A custom argument
  argument: usize,
}
