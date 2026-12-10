use bpaf::OptionParser;
use bpaf::Parser as _;
use bpaf::construct;
use bpaf::positional;

#[derive(Debug, Clone, Eq, PartialEq)]
pub(super) struct Options {
  message: String,
}

pub(super) fn options() -> OptionParser<Options> {
  let message = positional("MESSAGE").help("Message to print in a big friendly letters");
  construct!(Options {
    message
  })
  .to_options()
}
