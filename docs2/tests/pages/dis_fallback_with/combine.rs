//
use bpaf::OptionParser;
use bpaf::Parser as _;
use bpaf::construct;
use bpaf::long;
#[derive(Debug, Clone, Eq, PartialEq)]
pub(super) struct Options {
  version: usize,
}

pub(super) fn options() -> OptionParser<Options> {
  let version = long("version")
    .help("Specify protocol version")
    .argument("VERS")
    // suppose this reads a version from somewhere and can fail
    .fallback_with(|| "42".parse())
    .display_fallback();
  construct!(Options {
    version
  })
  .to_options()
}
