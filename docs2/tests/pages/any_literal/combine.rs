//
use bpaf::OptionParser;
use bpaf::Parser as _;
use bpaf::construct;
use bpaf::literal;

//
use super::shared::tag;
#[derive(Debug, Clone, Eq, PartialEq)]
pub(super) struct Options {
  block_size:  usize,
  count:       usize,
  output_file: String,
  turbo:       bool,
}

pub(super) fn options() -> OptionParser<Options> {
  let block_size = tag("bs=", "BLOCK", "How many bytes to read at once")
    .fallback(1024)
    .display_fallback();
  let count = tag("count=", "NUM", "How many blocks to read").fallback(1);
  let output_file = tag("of=", "FILE", "Save results into this file");

  // this consumes literal value of "+turbo" locate and produces `bool`
  let turbo = literal("+turbo")
    .help("Engage turbo mode!")
    .anywhere()
    .map(|()| true)
    .fallback(false);

  construct!(Options {
    block_size,
    count,
    output_file,
    turbo
  })
  .to_options()
}
