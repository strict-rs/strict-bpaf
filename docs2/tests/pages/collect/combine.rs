use std::collections::BTreeSet;

//
use bpaf::OptionParser;
use bpaf::Parser as _;
use bpaf::construct;
use bpaf::long;

#[derive(Debug, Clone, Eq, PartialEq)]
pub(super) struct Options {
  argument: BTreeSet<u32>,
  switches: BTreeSet<bool>,
}

pub(super) fn options() -> OptionParser<Options> {
  let argument = long("argument").help("important argument").argument("ARG").collect();
  let switches = long("switch").help("some switch").switch().collect();
  construct!(Options {
    argument,
    switches
  })
  .to_options()
}
