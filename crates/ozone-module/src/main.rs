//! The ozone module's command line: print the gas, and write or check the
//! conformance vectors. It calls the same functions the module runs.

use std::path::Path;
use std::process::ExitCode;

use gas_layer::conformance;
use ozone_module::{attenuation, profile, OzoneModule, DOBSON, OZONE_MASS};

const USAGE: &str = "usage:
  ozone-module describe
  ozone-module conformance write DIR
  ozone-module conformance check DIR";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let r = match args.as_slice() {
        ["describe"] => {
            describe();
            Ok(())
        }
        ["conformance", "write", dir] => conformance::write::<OzoneModule>(Path::new(dir)),
        ["conformance", "check", dir] => conformance::check::<OzoneModule>(Path::new(dir)),
        _ => Err(USAGE.to_string()),
    };
    match r {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

/// Prints the heights and densities, the attenuation, the temperature,
/// the column in Dobson units, and the vertical optical depth of each band
/// from height 0.
fn describe() {
    let p = profile();
    for (h, d) in p.heights.iter().zip(&p.density) {
        println!("height {h:>9.1} m  density {d:.6e} kg/m^3");
    }
    println!("attenuation {:?} m^2/kg", attenuation());
    println!("temperature {} K", p.temperature);
    let mass = gas_layer::column(&p.heights, &p.density, 0.0);
    println!(
        "column above 0 m {mass} kg/m^2, {} Dobson units",
        mass / OZONE_MASS / DOBSON
    );
    for (b, a) in p.attenuation.iter().enumerate() {
        println!("band {b} vertical optical depth {}", a * mass);
    }
}
