use bpaf::OptionParser;
use bpaf::Parser as _;
use bpaf::construct;
use bpaf::long;

pub(super) fn options() -> OptionParser<f64> {
  let miles = long("miles").help("Distance in miles").argument("MI");
  let km = long("kilo").help("Distance in kilometers").argument("KM");
  construct!([miles, km]).to_options()
}
