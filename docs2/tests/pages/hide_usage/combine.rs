//
use bpaf::OptionParser;
use bpaf::Parser as _;
use bpaf::construct;
use bpaf::long;
#[derive(Debug, Clone, Eq, PartialEq)]
pub(super) struct Options {
  argument: u32,
  switch:   bool,
}

pub(super) fn options() -> OptionParser<Options> {
  let argument = long("argument").help("important argument").argument("ARG").fallback(30);
  let switch = long("switch").help("not that important switch").switch().hide_usage();
  construct!(Options {
    argument,
    switch
  })
  .to_options()
}
