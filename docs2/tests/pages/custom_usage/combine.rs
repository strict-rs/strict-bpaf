//
use bpaf::OptionParser;
use bpaf::Parser as _;
use bpaf::construct;
use bpaf::doc::Style;
use bpaf::short;
#[derive(Debug, Clone, Eq, PartialEq)]
pub(super) struct Options {
  binary:  Option<String>,
  package: Option<String>,
}

pub(super) fn options() -> OptionParser<Options> {
  let binary = short('b')
    .long("binary")
    .help("Binary to run")
    .argument("BIN")
    .optional()
    .custom_usage(&[("--binary", Style::Literal), ("=", Style::Text), ("BINARY", Style::Metavar)]);

  let package = short('p')
    .long("package")
    .help("Package to check")
    .argument("PACKAGE")
    .optional();

  construct!(Options {
    binary,
    package
  })
  .to_options()
}
