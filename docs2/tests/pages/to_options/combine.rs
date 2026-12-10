//
use bpaf::OptionParser;
use bpaf::Parser as _;
use bpaf::construct;
use bpaf::short;
#[derive(Debug, Clone, Eq, PartialEq)]
pub(super) struct Options {
  argument: u32,
}

pub(super) fn options() -> OptionParser<Options> {
  let argument = short('i').argument::<u32>("ARG");
  construct!(Options {
    argument
  })
  .to_options()
  .version("3.1415")
  .descr("This is a short description")
  .header("It can contain multiple blocks, this block goes before options")
  .footer("This one goes after")
}
