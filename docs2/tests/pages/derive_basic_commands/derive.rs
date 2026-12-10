//
use bpaf::Bpaf;
#[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
#[bpaf(options)]
pub(super) enum Options {
  #[bpaf(command("run"))]
  /// Run a binary
  Run {
    /// Name of a binary crate
    name: String,
  },

  /// Run a self test
  #[bpaf(command)]
  Test,
}
