//
use bpaf::Doc;
use bpaf::OptionParser;
use bpaf::Parser as _;
use bpaf::construct;
use bpaf::short;
#[derive(Debug, Clone, Eq, PartialEq)]
pub(super) struct Options {
  release: bool,
  binary:  String,
}

pub(super) fn options() -> OptionParser<Options> {
  let release = short('r').long("release").help("Perform actions in release mode").switch();

  let binary = short('b').long("binary").help("Use this binary").argument("BIN");

  construct!(Options {
    release,
    binary
  })
  .to_options()
  .with_usage(|usage| {
    let mut doc = Doc::default();
    doc.emphasis("Usage: ");
    doc.literal("my_program");
    doc.text(" ");
    doc.doc(&usage);
    doc
  })
}
