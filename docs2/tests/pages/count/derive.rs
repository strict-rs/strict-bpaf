//
use bpaf::Bpaf;
#[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
#[bpaf(options)]
pub(super) struct Options {
  /// Increase the verbosity level
  #[bpaf(short('v'), long("verbose"), req_flag(()), count)]
  verbosity: usize,
}
