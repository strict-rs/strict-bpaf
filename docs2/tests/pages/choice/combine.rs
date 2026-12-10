//
use bpaf::OptionParser;
use bpaf::Parser as _;
use bpaf::choice;
use bpaf::construct;
use bpaf::long;

#[derive(Debug, Clone, Eq, PartialEq)]
pub(super) struct Options {
  desert: Option<&'static str>,
}

pub(super) fn options() -> OptionParser<Options> {
  let deserts = ["apple", "banana", "orange", "grape", "strawberry"]
    .iter()
    .map(|name| long(name).help("Pick one of the options").req_flag(*name).boxed());
  let desert = choice(deserts).optional();
  construct!(Options {
    desert
  })
  .to_options()
}
