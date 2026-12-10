//
use bpaf::OptionParser;
use bpaf::Parser;
use bpaf::construct;
use bpaf::positional;
use bpaf::short;
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Options {
  point:  Vec<Point>,
  rotate: bool,
}

#[derive(Debug, Clone, PartialEq)]
struct Point {
  start: (),
  x:     usize,
  y:     usize,
  z:     f64,
}

#[allow(
  clippy::single_call_fn,
  reason = "coordinates are positional and only make sense next to the flag they follow"
)]
fn point() -> impl Parser<Point> {
  let start = short('p').long("point").help("Point coordinates").req_flag(());
  let x = positional::<usize>("X").help("X coordinate of a point");
  let y = positional::<usize>("Y").help("Y coordinate of a point");
  let z = positional::<f64>("Z").help("Height of a point above the plane");
  construct!(Point {
    start,
    x,
    y,
    z
  })
  .adjacent()
}

pub(super) fn options() -> OptionParser<Options> {
  let rotate = short('r')
    .long("rotate")
    .help("Face the camera towards the first point")
    .switch();
  let point = point().many();
  construct!(Options {
    point,
    rotate
  })
  .to_options()
}
