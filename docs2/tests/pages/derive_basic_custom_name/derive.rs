//
use bpaf::Bpaf;
#[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
#[bpaf(options)]
pub(super) struct Options {
  /// A custom switch
  #[bpaf(short, long)]
  switch: bool,

  /// A custom argument
  #[bpaf(long("my-argument"), short('A'))]
  argument: usize,
}
