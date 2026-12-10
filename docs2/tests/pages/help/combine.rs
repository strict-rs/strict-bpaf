//
use bpaf::OptionParser;
use bpaf::Parser as _;
use bpaf::construct;
use bpaf::doc::Style;
use bpaf::long;
#[derive(Debug, Clone, Eq, PartialEq)]
pub(super) struct Options {
  number: u32,
}

pub(super) fn options() -> OptionParser<Options> {
  let number = long("number")
    .help(&[("Very", Style::Emphasis), (" important argument", Style::Text)][..])
    .argument::<u32>("N");
  construct!(Options {
    number
  })
  .to_options()
}
