//
use std::num::ParseIntError;
use std::str::FromStr as _;

//
use bpaf::Bpaf;
#[derive(Debug, Clone, Eq, PartialEq, Bpaf)]
#[bpaf(options)]
pub(super) struct Options {
  #[bpaf(argument::<String>("N"), parse(|text| Ok::<_, ParseIntError>(u32::from_str(&text)?.saturating_mul(2))))]
  number: u32,
}
