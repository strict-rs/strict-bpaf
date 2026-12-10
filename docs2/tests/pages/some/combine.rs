//
use bpaf::OptionParser;
use bpaf::Parser as _;
use bpaf::construct;
use bpaf::long;
#[derive(Debug, Clone, Eq, PartialEq)]
pub(super) struct Options {
  argument: Vec<u32>,
  switches: Vec<bool>,
}

pub(super) fn options() -> OptionParser<Options> {
  let argument = long("argument")
    .help("important argument")
    .argument("ARG")
    .some("want at least one argument");
  let switches = long("switch")
    .help("some switch")
    .req_flag(true)
    .some("want at least one switch");
  construct!(Options {
    argument,
    switches
  })
  .to_options()
}
