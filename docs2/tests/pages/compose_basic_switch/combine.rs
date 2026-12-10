use bpaf::OptionParser;
use bpaf::Parser as _;
use bpaf::short;

pub(super) fn options() -> OptionParser<bool> {
  let simple = short('s').long("simple").switch();
  simple.to_options()
}
