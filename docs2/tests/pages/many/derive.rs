//
use bpaf::Bpaf;
#[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
#[bpaf(options)]
pub(super) struct Options {
  /// important argument
  argument: Vec<u32>,
  /// some switch
  #[bpaf(long("switch"), switch)]
  switches: Vec<bool>,
}
