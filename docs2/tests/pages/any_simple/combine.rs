//
use std::ffi::OsString;

//
use bpaf::OptionParser;
use bpaf::Parser as _;
use bpaf::any;
use bpaf::construct;
use bpaf::short;
#[derive(Debug, Clone, Eq, PartialEq)]
pub(super) struct Options {
  turbo: bool,
  rest:  Vec<OsString>,
}

pub(super) fn options() -> OptionParser<Options> {
  let turbo = short('t').long("turbo").help("Engage the turbo mode").switch();
  let rest = any::<OsString, _, _>("REST", |word| (word != "--help").then_some(word))
    .help("app will pass anything unused to a child process")
    .many();
  construct!(Options {
    turbo,
    rest
  })
  .to_options()
}
