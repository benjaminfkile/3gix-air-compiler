//! The air module's command line: print the gas, and write or check the
//! conformance vectors. It calls the same functions the module runs.

use std::path::Path;
use std::process::ExitCode;

use air_module::{profile, rayleigh, AirModule};
use gas_layer::conformance;

const USAGE: &str = "usage:
  air-module describe
  air-module conformance write DIR
  air-module conformance check DIR";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let r = match args.as_slice() {
        ["describe"] => {
            describe();
            Ok(())
        }
        ["conformance", "write", dir] => conformance::write::<AirModule>(Path::new(dir)),
        ["conformance", "check", dir] => conformance::check::<AirModule>(Path::new(dir)),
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
/// the sea level scattering at three wavelengths, and the vertical
/// optical depth of each band from height 0.
fn describe() {
    let p = profile();
    for (h, d) in p.heights.iter().zip(&p.density) {
        println!("height {h:>9.1} m  density {d:.6e} kg/m^3");
    }
    println!("attenuation {:?} m^2/kg", p.attenuation);
    println!("temperature {} K", p.temperature);
    let mass = gas_layer::column(&p.heights, &p.density, 0.0);
    println!("column above 0 m {mass} kg/m^2");
    for (b, a) in p.attenuation.iter().enumerate() {
        println!("band {b} vertical optical depth {}", a * mass);
    }
    for um in [0.68, 0.55, 0.44] {
        println!(
            "scattering at {um} um at sea level {:.5e} per m, vertical optical depth {:.5}",
            rayleigh::scattering(air_module::standard::density(0.0), um),
            mass * rayleigh::cross_section(um) / air_module::standard::air_molecule_mass()
        );
    }
}
