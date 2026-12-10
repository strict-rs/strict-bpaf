//! I have group of options which could be used multiple times. All such groups should be kept
//! without overwriting previous one.
//!
//! $ `prometheus_sensors_exporter` \
//!     \
//!     `# 2 physical sensors located on physycial different i2c bus or address` \
//!     --sensor \
//!         --sensor-device=tmp102 \
//!         `--sensor-name="temperature_tmp102_outdoor"` \
//!         --sensor-i2c-bus=0 \
//!         --sensor-i2c-address=0x48 \
//!     --sensor \
//!         --sensor-device=tmp102 \
//!         `--sensor-name="temperature_tmp102_indoor"` \
//!         --sensor-i2c-bus=1 \
//!         --sensor-i2c-address=0x49 \

use std::io;
use std::io::Write as _;
use std::process::ExitCode;

use bpaf::Parser as _;
use bpaf::construct;
use bpaf::long;

/// Physical sensor
#[derive(Debug, Clone)]
struct Sensor {
  /// Sensor model
  device:  String,
  /// Name for humans
  name:    String,
  /// Bus the sensor is on
  bus_id:  usize,
  /// Address on this bus
  address: usize,
}

/// Values for the completion
const DEVICES: [(&str, &str); 6] = [
  ("temp100", "Main temperature sensor"),
  ("temp101", "Output temperature sensor"),
  ("tank01", "Temperature in a storage tank 1"),
  ("tank02", "Temperature in a storage tank 2"),
  ("tank03", "Temperature in a storage tank 3"),
  ("outdoor", "Outdoor temperature sensor"),
];

fn main() -> ExitCode {
  let sensor = long("sensor").req_flag(());
  let device = long("sensor-device").argument::<String>("DEVICE").complete(|input| {
    DEVICES
      .into_iter()
      .filter(|known| known.0.starts_with(input))
      .map(|known| (known.0, Some(known.1)))
      .collect()
  });
  let name = long("sensor-name").argument::<String>("NAME");

  // from_str needs to be replaced with `parse` that can deal with hex digits
  let bus_id = long("sensor-i2c-bus").argument::<usize>("BUS");
  let address = long("sensor-i2c-address").argument::<usize>("ADDRESS");
  let parameters = construct!(Sensor {
    device,
    name,
    bus_id,
    address
  });
  let sensors = construct!(sensor, parameters).adjacent().map(|pair| pair.1).many();

  sensors.to_options().run_with(|parsed| {
    let mut stdout = io::stdout().lock();
    parsed
      .iter()
      .try_for_each(|found| writeln!(stdout, "{}: {} at {}:{}", found.name, found.device, found.bus_id, found.address))
  })
}
