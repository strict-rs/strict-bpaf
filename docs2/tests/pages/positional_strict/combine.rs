//
use bpaf::OptionParser;
use bpaf::Parser as _;
use bpaf::construct;
use bpaf::long;
use bpaf::positional;
use bpaf::short;
#[derive(Debug, Clone, Eq, PartialEq)]
pub(super) struct Options {
  verbose: bool,
  binary:  String,
  args:    Vec<String>,
}

pub(super) fn options() -> OptionParser<Options> {
  let verbose = short('v').long("verbose").help("Produce detailed report").switch();
  let binary = long("bin").help("Binary to execute").argument("BIN");
  let args = positional("ARG").help("Arguments for the binary").strict().many();
  construct!(Options {
    verbose,
    binary,
    args
  })
  .to_options()
}
