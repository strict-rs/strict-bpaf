use bpaf::OptionParser;
use bpaf::Parser as _;
use bpaf::short;

pub(super) fn options() -> OptionParser<usize> {
  short('s')
    .long("size")
    .help("Defines size of an object")
    .argument::<usize>("SIZE")
    .to_options()
}
