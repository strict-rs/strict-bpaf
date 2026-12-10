//
use bpaf::Bpaf;
#[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
#[bpaf(options)]
pub(super) struct Options {
  // double the width
  #[bpaf(short, argument::<usize>("PX"), map(|width| width.saturating_mul(2)))]
  width: usize,

  // make sure the hight is below 10
  #[bpaf(argument::<usize>("LENGTH"), guard(|size| *size < 10, "must be less than 10"))]
  height: usize,
}
