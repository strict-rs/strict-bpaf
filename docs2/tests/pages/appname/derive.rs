//
use bpaf::Bpaf;
use bpaf::appname;
#[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
#[bpaf(options)]
pub(super) struct Options {
  /// Specify user name
  #[bpaf(short, long, argument::<String>("NAME"))]
  user: String,

  /// Specify user age
  #[bpaf(external)]
  appname: String,
}
