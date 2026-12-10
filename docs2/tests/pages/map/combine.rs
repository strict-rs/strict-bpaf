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
  let number = long("number").argument::<u32>("N").map(|number| number.saturating_mul(2));
  construct!(Options {
    number
  })
  .to_options()
}
