//
use bpaf::Bpaf;
#[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
#[bpaf(options, usage("Usage: my_program [--release] [--binary=BIN] ..."))]
pub(super) struct Options {
  #[bpaf(short, long)]
  /// Perform actions in release mode
  release: bool,
  #[bpaf(short, long, argument("BIN"))]
  /// Use this binary
  binary:  String,
}
