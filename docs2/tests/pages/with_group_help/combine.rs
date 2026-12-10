use bpaf::Doc;
use bpaf::OptionParser;
use bpaf::Parser as _;
use bpaf::construct;
use bpaf::doc::MetaInfo;
use bpaf::long;
#[derive(Debug, Clone, Eq, PartialEq)]
pub(super) struct Rectangle {
  width:  u32,
  height: u32,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub(super) struct Options {
  argument:  u32,
  rectangle: Rectangle,
}

#[allow(
  clippy::single_call_fn,
  reason = "signature of this function is what `with_group_help` expects"
)]
fn generate_rectangle_help(meta: MetaInfo<'_>) -> Doc {
  let mut buf = Doc::default();
  buf.text("The app takes a rectangle defined by width and height\n\nYou can customize the screen size using ");
  buf.meta(meta, true);
  buf.text(" parameters");
  buf
}

pub(super) fn options() -> OptionParser<Options> {
  let argument = long("argument").help("important argument").argument("ARG").fallback(30);
  let width = long("width").help("Width of the rectangle").argument("W").fallback(10);
  let height = long("height").help("Height of the rectangle").argument("H").fallback(10);
  let rectangle = construct!(Rectangle {
    width,
    height
  })
  .with_group_help(generate_rectangle_help);

  construct!(Options {
    argument,
    rectangle
  })
  .to_options()
}
