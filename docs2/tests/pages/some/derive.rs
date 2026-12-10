//
use bpaf::Bpaf;
#[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
#[bpaf(options)]
pub(super) struct Options {
  /// important argument
  #[bpaf(argument("ARG"), some("want at least one argument"))]
  argument: Vec<u32>,
  /// some switch
  #[bpaf(long("switch"), req_flag(true), some("want at least one switch"))]
  switches: Vec<bool>,
}
