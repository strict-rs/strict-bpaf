//
use bpaf::Bpaf;
use bpaf::Parser;
use bpaf::literal;

//
use super::shared::tag;
// This example is still technically derive API, but derive is limited to gluing
// things together and keeping macro complexity under control.
#[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
#[bpaf(options)]
pub(super) struct Options {
  // `external` here and below derives name from the field name, looking for
  // functions called `block_size`, `count`, etc that produce parsers of
  // the right type.
  // A different way would be to write down the name explicitly:
  // #[bpaf(external(block_size), fallback(1024), display_fallback)]
  #[bpaf(external, fallback(1024), display_fallback)]
  block_size:  usize,
  #[bpaf(external, fallback(1))]
  count:       usize,
  #[bpaf(external)]
  output_file: String,
  #[bpaf(external)]
  turbo:       bool,
}

#[allow(
  clippy::single_call_fn,
  reason = "comment in the struct refers to this function by name"
)]
fn block_size() -> impl Parser<usize> {
  tag("bs=", "BLOCK", "How many bytes to read at once")
}

#[allow(
  clippy::single_call_fn,
  reason = "number of blocks is parsed into the type of the field without an annotation"
)]
fn count() -> impl Parser<usize> {
  tag("count=", "NUM", "How many blocks to read")
}

#[allow(clippy::single_call_fn, reason = "the only required tag of the example")]
fn output_file() -> impl Parser<String> {
  tag("of=", "FILE", "Save results into this file")
}

#[allow(
  clippy::single_call_fn,
  reason = "a literal without a value is different from the tags above"
)]
fn turbo() -> impl Parser<bool> {
  literal("+turbo")
    .help("Engage turbo mode!")
    .anywhere()
    .map(|()| true)
    .fallback(false)
}
