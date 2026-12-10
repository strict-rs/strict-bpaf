use bpaf::Bpaf;

#[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
#[bpaf(options)]
pub(super) struct Options {
  /// Message to print in a big friendly letters
  #[bpaf(positional("MESSAGE"))]
  message: String,
}
