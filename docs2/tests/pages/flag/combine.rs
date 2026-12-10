//
use bpaf::OptionParser;
use bpaf::Parser;
use bpaf::construct;
use bpaf::long;
#[derive(Debug, Clone, Eq, PartialEq)]
pub(super) struct Options {
  decision: Decision,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub(super) enum Decision {
  Yes,
  No,
}

#[allow(
  clippy::single_call_fn,
  reason = "return type shows that a flag can produce any type"
)]
fn parse_decision() -> impl Parser<Decision> {
  long("decision").help("Positive decision").flag(Decision::Yes, Decision::No)
}

pub(super) fn options() -> OptionParser<Options> {
  let decision = parse_decision();
  construct!(Options {
    decision
  })
  .to_options()
}
