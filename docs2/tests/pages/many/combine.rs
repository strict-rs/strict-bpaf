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
  let argument = long("argument").help("important argument").argument("ARG").many();
  let switches = long("switch").help("some switch").switch().many();
  construct!(Options {
    argument,
    switches
  })
  .to_options()
}
