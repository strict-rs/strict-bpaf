//
use bpaf::OptionParser;
use bpaf::Parser as _;
use bpaf::construct;
use bpaf::long;
#[derive(Debug, Clone, Eq, PartialEq)]
pub(super) struct Options {
  version: Option<usize>,
  feature: Option<String>,
}
pub(super) fn options() -> OptionParser<Options> {
  let version = long("version").argument("VERS").optional();
  let feature = long("feature").argument("FEAT").optional();
  construct!(Options {
    version,
    feature
  })
  .to_options()
}
