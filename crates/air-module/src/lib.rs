//! The air module: the layer `air`, the gas of the U.S. Standard
//! Atmosphere 1976 with the Rayleigh scattering of air, the same over the
//! whole frame (A1 brief item 1).
//!
//! A compiler module in the sense of `client-compute.md` sections 2.2 and
//! 4: a WebAssembly binary with no imports, built with `gx-module-guest`
//! to module ABI v1, for a sheet layer that answers surface keys with gas
//! tiles (`matter-format.md` section 14). It reads no source tiles and no
//! inputs: every answer is a function of the key alone
//! ([`gas_layer::answer`]). The six level 0 gas tiles hold the whole gas;
//! every surface key of level 1 or deeper is the empty gas tile flagged
//! ENDS.
//!
//! - [`standard`]: the standard's density and temperature.
//! - [`rayleigh`]: Bucholtz's cross section and the band means.
//! - [`profile`]: the gas tile's fields: [`HEIGHTS`], the density at each,
//!   the attenuation, `albedo` 1 in every band (Rayleigh scattering
//!   absorbs nothing), `forward` 0 (the format's law at `g = 0` is
//!   Rayleigh's, `matter-format.md` 14.4), and the mass-weighted mean of
//!   the standard's temperature from the first height to 86 km.
//!
//! Heights are meters above the reference ellipsoid. The standard's zero
//! is mean sea level, which lies within about 100 m of the ellipsoid; the
//! module takes the one for the other.

#![warn(missing_docs)]

pub mod rayleigh;
pub mod standard;

use gas_layer::Profile;
use gx_core::gas::GasTile;
use gx_core::key::SurfaceKey;
use gx_module_guest::{gx_module, Module, Request, Tiles};

/// The air module (`client-compute.md` section 4).
pub struct AirModule;

/// The 32 heights of the gas tile, meters above the reference ellipsoid,
/// from 1,000 m below zero to 100 km.
///
/// Placed by the greedy rule that is optimal for the fewest heights at a
/// given largest error: from each height, the next is the highest one
/// whose exponential (`matter-format.md` 14.3) stays within the bound of
/// [`standard::density`] everywhere between them, with the bound the
/// least that 32 heights reach (1.80e-3), each rounded to a whole meter.
/// The test `exponential_rule_stays_close_to_the_standard` measures the
/// largest error between heights on a 25 m grid: 1.81e-3, at 95 km. One part in a
/// thousand, as the A1 brief asks, needs 40 heights by the same rule, more
/// than the format's 32: the curvature of the logarithm of the density
/// inside the layers with a gradient allows at most about 2 km between
/// heights for it.
pub const HEIGHTS: [f64; 32] = [
    -1000.0, 1584.0, 4021.0, 6320.0, 8489.0, 10536.0, 11086.0, 20518.0, 24843.0, 29256.0, 32475.0,
    35222.0, 38062.0, 40998.0, 44032.0, 47168.0, 51165.0, 52151.0, 55644.0, 59015.0, 62266.0,
    65403.0, 68429.0, 71349.0, 73420.0, 76671.0, 79825.0, 82886.0, 85857.0, 91254.0, 95774.0,
    100000.0,
];

/// The gas: the standard's density at each of [`HEIGHTS`], the Rayleigh
/// attenuation per band, albedo 1, forward 0, and the mass-weighted mean
/// temperature.
pub fn profile() -> Profile {
    Profile {
        heights: HEIGHTS.to_vec(),
        density: HEIGHTS.iter().map(|&z| standard::density(z)).collect(),
        attenuation: rayleigh::attenuation(),
        albedo: [1.0; 3],
        forward: 0.0,
        temperature: standard::mean_temperature(HEIGHTS[0]),
    }
}

/// The gas tile of `key` ([`profile`] at every vertex).
pub fn gas_tile(key: &SurfaceKey) -> GasTile {
    gas_layer::uniform_tile(key, &profile())
}

impl Module for AirModule {
    /// The layer reads no tiles.
    fn sources(_req: &Request) -> Vec<u64> {
        Vec::new()
    }

    /// Answers the request's key ([`gas_layer::answer`] with [`gas_tile`]).
    fn compile(req: &Request, _tiles: &Tiles) -> Result<Vec<u8>, String> {
        gas_layer::answer(&req.key, gas_tile).map_err(|e| format!("{}: {e}", req.key))
    }
}

gx_module!(AirModule);

#[cfg(test)]
mod tests {
    use super::*;
    use gx_core::gas;

    #[test]
    fn heights_ascend_within_the_format() {
        assert!(HEIGHTS.windows(2).all(|w| w[0] < w[1]));
        assert!(HEIGHTS.len() <= gas::MAX_HEIGHTS);
        assert_eq!(HEIGHTS[0], -1.0e3);
        assert_eq!(HEIGHTS[31], standard::Z_TOP);
    }

    #[test]
    fn exponential_rule_stays_close_to_the_standard() {
        let t = gas_tile(&SurfaceKey::new(4, 2, 0, 0, 0).unwrap());
        let mut worst: (f64, f64) = (0.0, 0.0);
        let mut z = HEIGHTS[0];
        while z <= standard::Z_TOP {
            let got = gas::density_at(&t, 32.0, 32.0, z);
            let e = (got / standard::density(z) - 1.0).abs();
            if e > worst.0 {
                worst = (e, z);
            }
            z += 25.0;
        }
        // The A1 brief's bound. It cannot hold: 32 heights reach 1.8e-3
        // at best and one part in a thousand needs 40 (see HEIGHTS). The
        // test is left failing until the brief or the format changes.
        assert!(
            worst.0 < 1.0e-3,
            "largest error {} at {} m",
            worst.0,
            worst.1
        );
    }

    #[test]
    fn scattering_at_sea_level_against_the_values_widely_used() {
        // The A1 brief: within 3 percent of 5.8e-6, 1.35e-5, and 3.31e-5
        // per meter at 680, 550, and 440 nm. Bucholtz's cross sections give
        // about 4.85e-6, 1.15e-5, and 2.87e-5, some 15 percent lower; with
        // the brief's own 0.097 for the vertical optical depth at 550 nm
        // (vertical_optical_depth_at_550_nm, which passes), 1.35e-5 at sea
        // level is not possible: it would make the depth about 0.114. The
        // test is left failing until the brief's values are settled.
        let rho = standard::density(0.0);
        for (um, want) in [(0.68, 5.8e-6), (0.55, 1.35e-5), (0.44, 3.31e-5)] {
            let got = rayleigh::scattering(rho, um);
            assert!(
                (got / want - 1.0).abs() < 0.03,
                "{um} um: {got} against {want}"
            );
        }
    }

    #[test]
    fn vertical_optical_depth_at_550_nm() {
        let p = profile();
        let mass = gas_layer::column(&p.heights, &p.density, 0.0);
        let tau = mass * rayleigh::cross_section(0.55) / standard::air_molecule_mass();
        assert!((tau - 0.097).abs() < 0.002, "{tau}");
        // The column agrees with P0 / g0 to the change of gravity with
        // height the standard's geopotential holds.
        let want = standard::P0 / standard::G0;
        assert!((mass / want - 1.0).abs() < 0.005, "{mass} {want}");
    }

    #[test]
    fn the_tile_holds_the_gas() {
        let t = gas_tile(&SurfaceKey::new(4, 0, 0, 0, 0).unwrap());
        assert_eq!(t.albedo, [1.0; 3]);
        assert_eq!(t.forward, 0.0);
        assert!(t.temperature > 216.65 && t.temperature < 294.65);
        assert!(t.attenuation[0] < t.attenuation[1] && t.attenuation[1] < t.attenuation[2]);
        assert_eq!(t.density(1, 0, 0), standard::density(HEIGHTS[1]) as f32);
    }
}
