use std::collections::BTreeSet;

//
use bpaf::Bpaf;

#[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
#[bpaf(options)]
pub(super) struct Options {
  /// important argument
  #[bpaf(argument::<u32>("ARG"), collect)]
  argument: BTreeSet<u32>,
  /// some switch
  #[bpaf(long("switch"), switch, collect)]
  switches: BTreeSet<bool>,
}
