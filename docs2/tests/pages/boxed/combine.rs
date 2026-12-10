//
use bpaf::OptionParser;
use bpaf::Parser as _;
use bpaf::long;

pub(super) fn options() -> OptionParser<u64> {
  // result is in meters
  let miles = long("distance")
    .help("distance in miles")
    .argument::<u64>("MILES")
    .map(|miles| miles.saturating_mul(1609));

  let km = long("distance")
    .help("distance in km")
    .argument::<u64>("KM")
    .map(|km| km.saturating_mul(1000));

  // suppose this is reading from config fule
  let use_metric = true;

  // without use of `boxed` here branches have different types so it won't typecheck
  // boxed make it so branches have the same type as long as they return the same type
  let distance = if use_metric { km.boxed() } else { miles.boxed() };

  distance.to_options()
}
