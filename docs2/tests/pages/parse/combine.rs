//
use std::num::ParseIntError;
use std::str::FromStr as _;

//
use bpaf::OptionParser;
use bpaf::Parser as _;
use bpaf::construct;
use bpaf::long;
#[derive(Debug, Clone, Eq, PartialEq)]
pub(super) struct Options {
  number: u32,
}

pub(super) fn options() -> OptionParser<Options> {
  let number = long("number")
    .argument::<String>("N")
    // normally you'd use argument::<u32> to get a numeric
    // value and `map` to double it
    .parse::<_, _, ParseIntError>(|text| Ok(u32::from_str(&text)?.saturating_mul(2)));
  construct!(Options {
    number
  })
  .to_options()
}
