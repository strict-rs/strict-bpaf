//
use bpaf::OptionParser;
use bpaf::Parser as _;
use bpaf::construct;
use bpaf::long;
#[derive(Debug, Clone, Eq, PartialEq)]
pub(super) struct Options {
  jobs: usize,
}

pub(super) fn options() -> OptionParser<Options> {
  let jobs = long("jobs")
    .help("Number of jobs")
    .argument("JOBS")
    .fallback(42)
    .display_fallback();
  construct!(Options {
    jobs
  })
  .to_options()
}
