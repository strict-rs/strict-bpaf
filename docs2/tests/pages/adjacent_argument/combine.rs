//
use bpaf::OptionParser;
use bpaf::Parser;
use bpaf::construct;
use bpaf::long;
#[derive(Debug, Clone, Eq, PartialEq)]
pub(super) struct Options {
  package: String,
}

#[allow(
  clippy::single_call_fn,
  reason = "`construct!` can call a function for a field, this page shows how"
)]
fn package() -> impl Parser<String> {
  long("package").short('p').help("Package to use").argument("SPEC").adjacent()
}

pub(super) fn options() -> OptionParser<Options> {
  construct!(Options { package() }).to_options()
}
