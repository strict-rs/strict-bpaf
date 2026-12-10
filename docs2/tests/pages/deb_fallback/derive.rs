//
use bpaf::Bpaf;
#[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
#[bpaf(options)]
pub(super) struct Options {
  /// Number of jobs
  #[bpaf(argument("JOBS"), fallback(42), debug_fallback)]
  jobs: usize,
}
