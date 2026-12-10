//
use bpaf::Bpaf;
#[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
#[bpaf(options)]
pub(super) struct Options {
  /// Produce verbose output
  // bpaf uses `switch` for `bool` fields in named
  // structs unless consumer attribute is present.
  // But it is also possible to give it explicit
  // consumer annotation to serve as a reminder:
  // #[bpaf(short, long, switch)]
  #[bpaf(short, long)]
  verbose: bool,

  /// Build artifacts in release mode
  // `flag` works with any type, not just `bool`
  #[bpaf(long("release"), flag(Mode::Release, Mode::Debug))]
  mode: Mode,

  /// Do not activate default features
  // default_features uses opposite values,
  // producing `true` when value is absent
  #[bpaf(long("no-default-features"), flag(false, true))]
  default_features: bool,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub(super) enum Mode {
  Release,
  Debug,
}
