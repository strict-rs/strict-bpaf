//
use bpaf::Bpaf;
#[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
#[bpaf(options)]
pub(super) struct Options {
  #[bpaf(argument::<u32>("N"), map(|number| number.saturating_mul(2)))]
  number: u32,
}
