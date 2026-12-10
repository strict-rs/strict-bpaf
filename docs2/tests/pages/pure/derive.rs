//
use bpaf::Bpaf;
#[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
#[bpaf(options)]
pub(super) struct Options {
  #[bpaf(argument("NAME"))]
  /// Use a custom user name
  name:  String,
  #[bpaf(pure(330))]
  money: u32,
}
