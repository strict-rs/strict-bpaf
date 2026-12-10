//
use bpaf::OptionParser;
use bpaf::Parser as _;
use bpaf::construct;
use bpaf::long;
use bpaf::short;
#[derive(Debug, Clone, Eq, PartialEq)]
pub(super) struct Options {
  verbose:          bool,
  mode:             Mode,
  default_features: bool,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub(super) enum Mode {
  Release,
  Debug,
}

pub(super) fn options() -> OptionParser<Options> {
  let verbose = short('v').long("verbose").help("Produce verbose output").switch();
  // `flag` works with any type, not just `bool`
  let mode = long("release")
    .help("Build artifacts in release mode")
    .flag(Mode::Release, Mode::Debug);
  let default_features = long("no-default-features")
    .help("Do not activate default features")
    // default_features uses opposite values,
    // producing `true` when value is absent
    .flag(false, true);

  construct!(Options {
    verbose,
    mode,
    default_features,
  })
  .to_options()
}
