//
use bpaf::OptionParser;
use bpaf::Parser as _;
use bpaf::construct;
use bpaf::long;
use bpaf::pure_with;
#[derive(Debug, Clone, Eq, PartialEq)]
pub(super) struct Options {
  name:  String,
  money: u32,
}

pub(super) fn options() -> OptionParser<Options> {
  // User can customise a name
  let name = long("name").help("Use a custom user name").argument("NAME");
  // but not starting amount of money
  let money = pure_with(|| "330".parse());
  construct!(Options {
    name,
    money
  })
  .to_options()
}
