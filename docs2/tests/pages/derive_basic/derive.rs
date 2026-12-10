use bpaf::Bpaf;

#[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
#[bpaf(options)]
pub(super) struct Options {
  /// Specify user name
  name: String,

  /// Specify user age
  age: usize,
}
