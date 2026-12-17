//! Rayleigh scattering of air: the cross section per molecule and its
//! mean over each band.
//!
//! Source: A. Bucholtz, "Rayleigh-scattering calculations for the
//! terrestrial atmosphere", Applied Optics 34(15), 2765 to 2773 (1995),
//! Table 3: the fitted formula for the total Rayleigh scattering cross
//! section of standard air, which includes the change of the
//! depolarization factor with wavelength,
//!
//! `sigma = A lambda^-(B + C lambda + D / lambda)`, `sigma` in cm^2,
//! `lambda` in micrometers,
//!
//! with one set of `A, B, C, D` from 0.2 to 0.5 um ([`SHORT`]) and one
//! above 0.5 um ([`LONG`]). The coefficients are also quoted in PNNL-16854
//! (Pacific Northwest National Laboratory, 2007), section 3.1.1.
//!
//! The mass attenuation of a band is the flat mean of `sigma` over the
//! band's wavelengths ([`gas_layer::BANDS_NM`]), each wavelength weighted
//! alike, divided by the mean mass of an air molecule
//! ([`crate::standard::air_molecule_mass`]).

use gas_layer::{band_mean, pow, BANDS_NM};
use gx_core::gas::BANDS;

use crate::standard::air_molecule_mass;

/// One set of Bucholtz's coefficients: `A` (cm^2), `B`, `C` (per um), `D`
/// (um).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Fit {
    /// `A`, square centimeters.
    pub a: f64,
    /// `B`.
    pub b: f64,
    /// `C`, per micrometer.
    pub c: f64,
    /// `D`, micrometers.
    pub d: f64,
}

/// Bucholtz (1995), Table 3, cross section, 0.2 to 0.5 um.
pub const SHORT: Fit = Fit {
    a: 3.01577e-28,
    b: 3.55212,
    c: 1.35579,
    d: 0.11563,
};

/// Bucholtz (1995), Table 3, cross section, above 0.5 um.
pub const LONG: Fit = Fit {
    a: 4.01061e-28,
    b: 3.99668,
    c: 1.10298e-3,
    d: 2.71393e-2,
};

/// The wavelength where the two fits meet, micrometers (Bucholtz 1995,
/// Table 3).
pub const SPLIT_UM: f64 = 0.5;

/// Number of Simpson steps per band in [`attenuation`]: the formula is
/// smooth, so 400 intervals over 100 nm leave the mean exact to far below
/// `f32`.
pub const STEPS: usize = 200;

/// The Rayleigh scattering cross section of one molecule of air at
/// wavelength `um` micrometers, square meters: Bucholtz's formula with
/// [`SHORT`] up to [`SPLIT_UM`] and [`LONG`] above it.
pub fn cross_section(um: f64) -> f64 {
    let f = if um <= SPLIT_UM { SHORT } else { LONG };
    // 1 cm^2 is 1e-4 m^2.
    f.a * pow(um, -(f.b + f.c * um + f.d / um)) * 1.0e-4
}

/// The mean cross section over the band of `BANDS_NM[band]`, square
/// meters. The middle band starts at 500 nm, where the long fit starts
/// too; the short band ends there, where the short fit ends.
pub fn band_cross_section(band: usize) -> f64 {
    let (lo, hi) = BANDS_NM[band];
    if hi <= SPLIT_UM * 1.0e3 {
        // The short band: the short fit over the whole band, end included.
        band_mean(|nm| cross_section(nm * 1.0e-3), lo, hi, STEPS)
    } else {
        band_mean(
            |nm| cross_section((nm * 1.0e-3).max(SPLIT_UM + f64::EPSILON)),
            lo,
            hi,
            STEPS,
        )
    }
}

/// Mass attenuation per band, long to short wavelength, m^2/kg: the band
/// mean cross section over the mass of an air molecule.
pub fn attenuation() -> [f64; BANDS] {
    [0, 1, 2].map(|b| band_cross_section(b) / air_molecule_mass())
}

/// The volume scattering coefficient of air at density `rho` kg/m^3 and
/// wavelength `um` micrometers, per meter.
pub fn scattering(rho: f64, um: f64) -> f64 {
    rho / air_molecule_mass() * cross_section(um)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn falls_with_wavelength_close_to_the_fourth_power() {
        for um in [0.3, 0.45, 0.55, 0.7, 0.9] {
            let r = cross_section(um) / cross_section(um * 1.01);
            // Bucholtz's exponent is between 3.9 and 4.5 here.
            assert!(r > 1.01f64.powf(3.9) && r < 1.01f64.powf(4.5), "{um} {r}");
        }
        let a = attenuation();
        assert!(a[0] < a[1] && a[1] < a[2]);
    }

    #[test]
    fn the_two_fits_nearly_meet() {
        let below = cross_section(SPLIT_UM);
        let above = cross_section(SPLIT_UM + 1e-12);
        assert!((below / above - 1.0).abs() < 0.01, "{below} {above}");
    }
}
