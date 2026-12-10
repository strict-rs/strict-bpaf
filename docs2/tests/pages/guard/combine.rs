//
use bpaf::OptionParser;
use bpaf::Parser as _;
use bpaf::construct;
use bpaf::long;
#[derive(Debug, Clone, Eq, PartialEq)]
pub(super) struct Options {
  number: u32,
}

pub(super) fn options() -> OptionParser<Options> {
  let number = long("number")
    .argument::<u32>("N")
    .guard(|number| *number <= 10, "Values greater than 10 are only available in the DLC pack!");
  construct!(Options {
    number
  })
  .to_options()
}
