//
use bpaf::OptionParser;
use bpaf::Parser as _;
use bpaf::construct;
use bpaf::short;
#[derive(Debug, Clone, Eq, PartialEq)]
pub(super) struct Options {
  name: String,
}

pub(super) fn options() -> OptionParser<Options> {
  let name = short('n')
    .long("name")
    .help("Specify character's name")
    .argument("NAME")
    .complete(|input| {
      ["Yuri", "Lupusregina", "Solution", "Shizu", "Entoma"]
        .into_iter()
        .filter(|name| name.starts_with(input))
        .map(|name| (name, None))
        .collect()
    });
  construct!(Options {
    name
  })
  .to_options()
}
