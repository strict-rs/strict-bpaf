//
use bpaf::Bpaf;
#[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
#[bpaf(options)]
pub(super) struct Options {
  #[bpaf(argument("VERS"))]
  version: Option<usize>,
  #[bpaf(argument("FEAT"))]
  feature: Option<String>,
}
