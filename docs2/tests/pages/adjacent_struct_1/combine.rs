//
use bpaf::OptionParser;
use bpaf::Parser;
use bpaf::construct;
use bpaf::long;
use bpaf::short;
#[derive(Debug, Clone, Eq, PartialEq)]
pub(super) struct Options {
  rect:   Vec<Rect>,
  mirror: bool,
}

#[derive(Debug, Clone, Eq, PartialEq)]
struct Rect {
  start:   (),
  width:   usize,
  height:  usize,
  painted: bool,
}

#[allow(
  clippy::single_call_fn,
  reason = "one rectangle is a complete parser, options only repeat it"
)]
fn rect() -> impl Parser<Rect> {
  let start = long("rect").help("Define a new rectangle").req_flag(());
  let width = short('w')
    .long("width")
    .help("Rectangle width in pixels")
    .argument::<usize>("PX");
  let height = short('h')
    .long("height")
    .help("Rectangle height in pixels")
    .argument::<usize>("PX");
  let painted = short('p').long("painted").help("Should rectangle be filled?").switch();
  construct!(Rect {
    start,
    width,
    height,
    painted,
  })
  .adjacent()
}

pub(super) fn options() -> OptionParser<Options> {
  let mirror = long("mirror").help("Mirror the image").switch();
  let rect = rect().many();
  construct!(Options {
    rect,
    mirror
  })
  .to_options()
}
