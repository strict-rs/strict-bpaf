//
use bpaf::Bpaf;
const DLC_NEEDED: &str = "Values greater than 10 are only available in the DLC pack!";

#[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
#[bpaf(options)]
pub(super) struct Options {
  #[bpaf(argument("N"), guard(|number| *number <= 10, DLC_NEEDED))]
  number: u32,
}
