use bpaf::OptionParser;
use bpaf::Parser as _;
use bpaf::positional;

pub(super) fn options() -> OptionParser<String> {
  let simple = positional("URL").help("Url to open");
  simple.to_options()
}
