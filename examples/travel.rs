//! A somewhat fancy example of a typical `bpaf` usage.
//!
//! Most important thing is probably a notion of "A pair of values, where each value can be one of
//! two different values", here it's distance which can be miles and kilometers and speed - miles
//! and kilometers per hours. Generated usage line can give a better hint to what's going on

use std::io;
use std::io::Write as _;
use std::process::ExitCode;

use bpaf::Parser as _;
use bpaf::construct;
use bpaf::long;

/// Part of a travel
#[derive(Clone, Copy, Debug)]
enum Segment {
  /// Takes this many hours
  Time(u64),
  /// Time depends on the speed
  SpeedDistance {
    /// Meters per hour
    speed: u64,
    /// Meters
    dist:  u64,
  },
}

/// Meters in a mile
const MILE: u64 = 1609;

/// Meters in a kilometer
const KILOMETER: u64 = 1000;

fn main() -> ExitCode {
  // Suppose we want to calculate a total time of a travel, where parts of
  // a travel can be given either as pairs of speed and distance or just by time.
  // Speed can be given by KPH or MPH. Distance - either miles or km.

  // parsers for speeds. Both speeds are converted to the same units
  let mph = long("mph")
    .help("speed in MPH")
    .argument::<u64>("SPEED")
    .map(|miles| miles.saturating_mul(MILE));
  let kph = long("kph")
    .help("Speed in KPH")
    .argument::<u64>("SPEED")
    .map(|kilometers| kilometers.saturating_mul(KILOMETER));

  // speed is either kph or mph, conversion to the same units is handled by the parser
  let speed = construct!([mph, kph]);

  // parsers for distances, both are converted to the same units
  let km = long("km")
    .help("Distance in KM")
    .argument::<u64>("KMs")
    .map(|kilometers| kilometers.saturating_mul(KILOMETER));
  let mi = long("mi")
    .help("distance in miles")
    .argument::<u64>("MILES")
    .map(|miles| miles.saturating_mul(MILE));
  let dist = construct!([mi, km]);

  // time is trivially converted to time segment
  let segment_time = long("time")
    .help("Travel time in hours")
    .argument::<u64>("TIME")
    .map(Segment::Time);

  // parsed speed/distance is packed into SpeedDistance segment
  let segment_speed = construct!(Segment::SpeedDistance {
    speed,
    dist
  });

  // segment can be either of two defined
  let segment = construct!([segment_speed, segment_time]);

  // and we have several of them.
  let parser = segment
    .many()
    .guard(|segments| !segments.is_empty(), "need at least one segment")
    .guard(
      |segments| segments.len() < 10,
      "for more than 9 segments you need to purchase a premium subscription",
    );

  let descr = "Accepts one or more travel segments";
  let header = "You need to specify one or more travel segments, segment is defined by
a pair of speed and distance or by time.

This example defines two separate travel segments, one given by speed/distance combo and one by time
    travel --km 180 --kph 35 --time";
  let decorated = parser.to_options().descr(descr).header(header);

  // help message tries to explain what's needed:
  // either --time OR one speed and one distance, both can be given in miles or km.
  // number of speed flags must correspond to number of distance flags, more or
  // less results in parser error messages
  decorated.run_with(|segments| {
    segments.into_iter().try_for_each(|part| match part {
      Segment::Time(hours) => writeln!(io::stdout(), "{hours} hours"),
      Segment::SpeedDistance {
        speed: per_hour,
        dist: meters,
      } => writeln!(io::stdout(), "{meters} meters at {per_hour} meters per hour"),
    })
  })
}
