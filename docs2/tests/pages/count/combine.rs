//
use bpaf::OptionParser;
use bpaf::Parser as _;
use bpaf::construct;
use bpaf::short;
#[derive(Debug, Clone, Eq, PartialEq)]
pub(super) struct Options {
  verbosity: usize,
}

pub(super) fn options() -> OptionParser<Options> {
  let verbosity = short('v')
    .long("verbose")
    .help("Increase the verbosity level")
    .req_flag(())
    .count();

  construct!(Options {
    verbosity
  })
  .to_options()
}
