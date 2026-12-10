//
use bpaf::OptionParser;
use bpaf::Parser;
use bpaf::construct;
use bpaf::long;
use bpaf::positional;
use bpaf::short;
#[derive(Debug, Clone, Eq, PartialEq)]
pub(super) struct Options {
  meal:    Vec<Meal>,
  premium: bool,
}

#[derive(Debug, Clone, Eq, PartialEq)]
struct Meal {
  start: (),
  spicy: Option<usize>,
  drink: bool,
  dish:  usize,
}

/// You can mix all sorts of things inside the adjacent group
#[allow(
  clippy::single_call_fn,
  reason = "a group with every kind of items inside reads better as a parser of its own"
)]
fn meal() -> impl Parser<Meal> {
  let start = short('o')
    .long("meal")
    .help("A meal [o]rder consists of a main dish with an optional drink")
    .req_flag(());
  let spicy = long("spicy")
    .help("On a scale from 1 to a lot, how spicy do you want your meal?")
    .argument::<usize>("SPICY")
    .optional();
  let drink = long("drink").help("Do you want drink with your meal?").switch();
  let dish = positional::<usize>("DISH").help("Main dish number");
  construct!(Meal {
    start,
    spicy,
    drink,
    dish
  })
  .adjacent()
}

pub(super) fn options() -> OptionParser<Options> {
  let premium = short('p')
    .long("premium")
    .help("Do you want to opt in for premium service?")
    .switch();
  let meal = meal().many();
  construct!(Options {
    meal,
    premium
  })
  .to_options()
}
