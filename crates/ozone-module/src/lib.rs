//! The ozone module: the layer `air-ozone`, ozone that absorbs and does
//! not scatter, the same over the whole frame (A1 brief item 2).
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
//! # The numbers
//!
//! - The profile [`PROFILE`]: the ozone number density and the
//!   temperature against height of the U.S. standard (mid-latitude)
//!   profile of G. P. Anderson, S. A. Clough, F. X. Kneizys, J. H.
//!   Chetwynd, and E. P. Shettle, "AFGL atmospheric constituent profiles
//!   (0 to 120 km)", AFGL-TR-86-0110 (1986), as distributed in the file
//!   `afglus.dat` of the libRadtran package (version 2.0.6, directory
//!   `data/atmmod`), every row from 0 to 100 km. Its peak is 4.894e12 per
//!   cm^3 at 22 km and its column about 344 Dobson units.
//! - The mass of an ozone molecule [`OZONE_MASS`]: three times the
//!   standard atomic weight of oxygen, 15.9994 (IUPAC; the value the U.S.
//!   Standard Atmosphere 1976 uses), over the Avogadro constant
//!   6.02214076e23 per mole (CODATA 2018, exact).
//! - The cross sections [`CROSS_SECTION`]: the flat mean over each band
//!   of the measured absorption cross sections at 223 K of A. Serdyuchenko,
//!   V. Gorshelev, M. Weber, W. Chehade, and J. P. Burrows, "High spectral
//!   resolution ozone absorption cross-sections, Part 2: Temperature
//!   dependence", Atmospheric Measurement Techniques 7, 625 to 636 (2014),
//!   file `SerdyuchenkoGorshelev5digits.dat` of the University of Bremen
//!   (IUP, molecular spectroscopy group, created 2012-03-05), on its
//!   0.01 nm grid of vacuum wavelengths, by the trapezoid rule over each
//!   band's ends ([`gas_layer::BANDS_NM`]). `scripts/band-means.py`
//!   recomputes them from that file. 223 K is the file's temperature
//!   nearest the profile's ozone-weighted mean temperature, 225.4 K. The
//!   difference between vacuum and air wavelengths, about 0.14 nm, is
//!   left out.
//!
//! The attenuation of a band is its cross section over [`OZONE_MASS`];
//! `albedo` is 0 and `forward` 0 (absorption only); the temperature is the
//! mass-weighted mean of the profile's temperature. The tile holds the
//! profile at the 32 heights of [`HEIGHTS`]; heights are meters above the
//! reference ellipsoid, the profile's zero being mean sea level, within
//! about 100 m of it. Below 0 the tile keeps the value at 0 (section
//! 14.3).

#![warn(missing_docs)]

use gas_layer::Profile;
use gx_core::gas::{GasTile, BANDS};
use gx_core::key::SurfaceKey;
use gx_module_guest::{gx_module, Module, Request, Tiles};

/// The ozone module (`client-compute.md` section 4).
pub struct OzoneModule;

/// The profile: (height in meters, ozone number density per cm^3,
/// temperature in kelvin), every row of `afglus.dat` (Anderson and others
/// 1986, U.S. standard) from 0 to 100 km, as printed there.
pub const PROFILE: [(f64, f64, f64); 46] = [
    (0.0, 6.777680e11, 288.200),
    (1000.0, 6.779402e11, 281.700),
    (2000.0, 6.778279e11, 275.200),
    (3000.0, 6.274337e11, 268.700),
    (4000.0, 5.771448e11, 262.200),
    (5000.0, 5.772576e11, 255.700),
    (6000.0, 5.645776e11, 249.200),
    (7000.0, 6.151052e11, 242.700),
    (8000.0, 6.526804e11, 236.200),
    (9000.0, 8.910379e11, 229.700),
    (10000.0, 1.129443e12, 223.300),
    (11000.0, 1.630876e12, 216.800),
    (12000.0, 2.008345e12, 216.700),
    (13000.0, 2.132992e12, 216.700),
    (14000.0, 2.383717e12, 216.700),
    (15000.0, 2.634525e12, 216.700),
    (16000.0, 3.012286e12, 216.700),
    (17000.0, 3.513520e12, 216.700),
    (18000.0, 4.015110e12, 216.700),
    (19000.0, 4.390890e12, 216.700),
    (20000.0, 4.768571e12, 216.700),
    (21000.0, 4.769100e12, 217.600),
    (22000.0, 4.894274e12, 218.600),
    (23000.0, 4.768192e12, 219.600),
    (24000.0, 4.518265e12, 220.600),
    (25000.0, 4.266877e12, 221.600),
    (27500.0, 3.272892e12, 224.000),
    (30000.0, 2.509799e12, 226.500),
    (32500.0, 1.860945e12, 229.588),
    (35000.0, 1.380096e12, 236.500),
    (37500.0, 9.656401e11, 243.435),
    (40000.0, 6.066300e11, 250.400),
    (42500.0, 3.597860e11, 257.300),
    (45000.0, 2.147250e11, 264.200),
    (47500.0, 1.197200e11, 270.600),
    (50000.0, 6.621600e10, 270.700),
    (55000.0, 2.125800e10, 260.800),
    (60000.0, 7.068600e09, 247.000),
    (65000.0, 2.370200e09, 233.300),
    (70000.0, 5.169000e08, 219.600),
    (75000.0, 2.086750e08, 208.400),
    (80000.0, 1.149600e08, 198.600),
    (85000.0, 8.555000e07, 188.900),
    (90000.0, 4.995200e07, 186.900),
    (95000.0, 2.046800e07, 188.400),
    (100000.0, 4.756001e06, 195.100),
];

/// The heights of the gas tile, meters: 32 of the rows of [`PROFILE`],
/// every kilometer around the peak and fewer where the density changes
/// slowly. The test `the_tile_keeps_the_column` checks that the tile's
/// column is that of the whole profile to within 1 percent.
pub const HEIGHTS: [f64; 32] = [
    0.0, 2000.0, 4000.0, 6000.0, 8000.0, 10000.0, 11000.0, 12000.0, 14000.0, 16000.0, 18000.0,
    19000.0, 20000.0, 21000.0, 22000.0, 23000.0, 24000.0, 25000.0, 27500.0, 30000.0, 32500.0,
    35000.0, 37500.0, 40000.0, 45000.0, 50000.0, 55000.0, 60000.0, 65000.0, 70000.0, 80000.0,
    100000.0,
];

/// The standard atomic weight of oxygen, g/mol (IUPAC; also the U.S.
/// Standard Atmosphere 1976's).
pub const OXYGEN_WEIGHT: f64 = 15.9994;

/// The Avogadro constant, per mole (CODATA 2018, exact).
pub const AVOGADRO: f64 = 6.02214076e23;

/// The mass of one ozone molecule, kg: three oxygen atoms.
pub const OZONE_MASS: f64 = 3.0 * OXYGEN_WEIGHT * 1.0e-3 / AVOGADRO;

/// Mean absorption cross section per molecule per band, long to short
/// wavelength (600 to 700, 500 to 600, 400 to 500 nm), cm^2: Serdyuchenko
/// and others (2014) at 223 K, averaged as the crate documentation says.
pub const CROSS_SECTION: [f64; BANDS] = [2.66294e-21, 3.25610e-21, 3.05048e-22];

/// The temperature of the cross sections, K (a column of the data file).
pub const CROSS_SECTION_TEMPERATURE: f64 = 223.0;

/// One Dobson unit, molecules per square meter: a layer 10 um thick at
/// 273.15 K and 101325 Pa, 1e-5 m times the Loschmidt constant
/// 2.686780111e25 per m^3 (CODATA 2018).
pub const DOBSON: f64 = 1.0e-5 * 2.686780111e25;

/// The density of the profile's row `k`, kg/m^3: number density per cm^3
/// times 1e6 cm^3/m^3 times [`OZONE_MASS`].
pub fn row_density(k: usize) -> f64 {
    PROFILE[k].1 * 1.0e6 * OZONE_MASS
}

/// The row of [`PROFILE`] at height `h` meters.
fn row(h: f64) -> usize {
    PROFILE
        .iter()
        .position(|r| r.0 == h)
        .expect("every height is a row of the profile")
}

/// Mass attenuation per band, m^2/kg: [`CROSS_SECTION`] in m^2 over
/// [`OZONE_MASS`].
pub fn attenuation() -> [f64; BANDS] {
    CROSS_SECTION.map(|s| s * 1.0e-4 / OZONE_MASS)
}

/// The mass-weighted mean of the profile's temperature, K: over each step
/// between rows, the mass by the format's exponential rule times the mean
/// of the two temperatures, summed and divided by the mass.
pub fn mean_temperature() -> f64 {
    let (mut mass, mut heat) = (0.0, 0.0);
    for k in 1..PROFILE.len() {
        let h = [PROFILE[k - 1].0, PROFILE[k].0];
        let m = gas_layer::column(&h, &[row_density(k - 1), row_density(k)], h[0]);
        mass += m;
        heat += m * 0.5 * (PROFILE[k - 1].2 + PROFILE[k].2);
    }
    heat / mass
}

/// The gas: the profile's density at each of [`HEIGHTS`], the
/// attenuation, albedo 0, forward 0, and the mean temperature.
pub fn profile() -> Profile {
    Profile {
        heights: HEIGHTS.to_vec(),
        density: HEIGHTS.iter().map(|&h| row_density(row(h))).collect(),
        attenuation: attenuation(),
        albedo: [0.0; BANDS],
        forward: 0.0,
        temperature: mean_temperature(),
    }
}

/// The gas tile of `key` ([`profile`] at every vertex).
pub fn gas_tile(key: &SurfaceKey) -> GasTile {
    gas_layer::uniform_tile(key, &profile())
}

impl Module for OzoneModule {
    /// The layer reads no tiles.
    fn sources(_req: &Request) -> Vec<u64> {
        Vec::new()
    }

    /// Answers the request's key ([`gas_layer::answer`] with [`gas_tile`]).
    fn compile(req: &Request, _tiles: &Tiles) -> Result<Vec<u8>, String> {
        gas_layer::answer(&req.key, gas_tile).map_err(|e| format!("{}: {e}", req.key))
    }
}

gx_module!(OzoneModule);

#[cfg(test)]
mod tests {
    use super::*;

    /// The column of the whole profile above 0, kg/m^2.
    fn profile_column() -> f64 {
        let h: Vec<f64> = PROFILE.iter().map(|r| r.0).collect();
        let d: Vec<f64> = (0..PROFILE.len()).map(row_density).collect();
        gas_layer::column(&h, &d, 0.0)
    }

    fn tile_column() -> f64 {
        let p = profile();
        gas_layer::column(&p.heights, &p.density, 0.0)
    }

    #[test]
    fn heights_are_rows_and_ascend() {
        assert!(HEIGHTS.windows(2).all(|w| w[0] < w[1]));
        assert!(PROFILE.windows(2).all(|w| w[0].0 < w[1].0));
        for h in HEIGHTS {
            assert_eq!(PROFILE[row(h)].0, h);
        }
        let peak = PROFILE.iter().max_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
        assert_eq!(peak.0, 22000.0);
    }

    #[test]
    fn column_in_dobson_units() {
        let du = |mass: f64| mass / OZONE_MASS / DOBSON;
        let (whole, tile) = (du(profile_column()), du(tile_column()));
        assert!(whole > 300.0 && whole < 350.0, "{whole}");
        assert!(tile > 300.0 && tile < 350.0, "{tile}");
        println!("column: profile {whole} DU, tile {tile} DU");
    }

    #[test]
    fn the_tile_keeps_the_column() {
        let (whole, tile) = (profile_column(), tile_column());
        assert!((tile / whole - 1.0).abs() < 0.01, "{tile} {whole}");
    }

    #[test]
    fn vertical_optical_depth_per_band() {
        let mass = tile_column();
        let tau = attenuation().map(|a| a * mass);
        // Near 0.03 to 0.045 around 600 nm, far less in the short band.
        let near_600 = tau[0].max(tau[1]);
        assert!((0.03..=0.045).contains(&near_600), "{tau:?}");
        assert!(tau[2] < 0.2 * near_600, "{tau:?}");
        println!("vertical optical depth {tau:?}");
    }

    #[test]
    fn absorbs_and_does_not_scatter() {
        let t = gas_tile(&SurfaceKey::new(4, 1, 0, 0, 0).unwrap());
        assert_eq!(t.albedo, [0.0; 3]);
        assert_eq!(t.forward, 0.0);
        let mean = mean_temperature();
        assert!((mean - CROSS_SECTION_TEMPERATURE).abs() < 5.0, "{mean}");
    }
}
