use bpaf::OptionParser;
use bpaf::Parser as _;
use bpaf::long;

pub(super) fn options() -> OptionParser<Vec<u32>> {
  let argument = long("argument").help("important argument").argument("ARG").many();
  argument.to_options()
}
