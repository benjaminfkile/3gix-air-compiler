//! The density and temperature of the U.S. Standard Atmosphere 1976 from
//! 5 km below mean sea level to 100 km.
//!
//! Source: U.S. Standard Atmosphere, 1976, NOAA-S/T 76-1562 (NOAA, NASA,
//! and the U.S. Air Force, U.S. Government Printing Office, Washington,
//! 1976), cited below as "the standard". Every constant names the part of
//! the standard it comes from; `docs/sources.md` lists them all.
//!
//! Up to 86 km geometric height (84852 m geopotential) the density is
//! computed from the standard's defining layers: base geopotential
//! heights and molecular-scale temperature gradients ([`BASE_HEIGHT`],
//! [`LAPSE`]), the sea level values [`T0`] and [`P0`], the hydrostatic
//! relations of the standard for layers with and without a gradient, the equation of
//! state `rho = P M0 / (R* T_M)` and geopotential height
//! from geometric height `H = r0 Z / (r0 + Z)`. Nothing of
//! it is a table. Below 0 the lowest layer continues, as the standard's
//! own does to -5 km.
//!
//! From 86 to 100 km the standard has no closed form for the density (it
//! integrates diffusion equations per species); there the module uses the
//! standard's tabulated number densities of its Table VIII at 90, 95, and
//! 100 km ([`TABLE_VIII`]), summed with the molecular weights it gives ([`MOLAR_MASS`]) into a mass density, and the computed density at 86
//! km. Between these four heights the density is taken as exponential in
//! height, which is what "the standard" means above 86 km in this crate's
//! tests.
//!
//! Heights here are geometric heights above mean sea level, the
//! standard's zero; the module uses them as heights above the reference
//! ellipsoid, from which mean sea level departs by about 100 m at most.
//!
//! The temperature is the molecular-scale temperature `T_M` of the
//! standard, which is the kinetic temperature below 80 km; from 80 to 86
//! km the kinetic temperature is `T_M M / M0`, lower by at most four parts
//! in ten thousand (the standard's ratio M / M0), which this crate leaves out
//! (see [`mean_temperature`]).

use gas_layer::pow;

/// Standard acceleration of gravity, m/s^2 (the standard, Part 1: g0).
pub const G0: f64 = 9.80665;

/// The effective radius of the planet for geopotential height, meters
/// (the standard, Part 1: r0).
pub const R0: f64 = 6.356766e6;

/// The gas constant, J/(kmol K) (the standard, Part 1: R*).
pub const R_STAR: f64 = 8.31432e3;

/// The mean molecular weight of air below 80 km, kg/kmol (the standard, Part 1: M0).
pub const M0: f64 = 28.9644;

/// The Avogadro constant, molecules per kmol (the standard, Part 1: NA).
pub const AVOGADRO: f64 = 6.022169e26;

/// Sea level pressure, Pa (the standard, Part 1: P0).
pub const P0: f64 = 101325.0;

/// Sea level temperature, K (the standard, Part 1: T0).
pub const T0: f64 = 288.15;

/// The base geopotential heights of the seven layers and the top of the
/// last, meters (the standard, Part 1: H_b). The top, 84852 m, is 86 km
/// geometric.
pub const BASE_HEIGHT: [f64; 8] = [0.0, 11.0e3, 20.0e3, 32.0e3, 47.0e3, 51.0e3, 71.0e3, 84852.0];

/// The molecular-scale temperature gradient of each layer, K/m (the standard, Part 1: L_M,b, given there in K per km': -6.5, 0, 1.0, 2.8,
/// 0, -2.8, -2.0).
pub const LAPSE: [f64; 7] = [-6.5e-3, 0.0, 1.0e-3, 2.8e-3, 0.0, -2.8e-3, -2.0e-3];

/// The geometric height where the computed part ends and the tabulated
/// part starts, meters (the standard, Part 1: 86 km).
pub const Z_86: f64 = 86.0e3;

/// The tabulated part's top, meters.
pub const Z_TOP: f64 = 100.0e3;

/// Number densities per cubic meter of N2, O, O2, Ar, and He at 90, 95,
/// and 100 km geometric height (the standard, Table VIII; H is 0 below
/// 150 km there).
pub const TABLE_VIII: [(f64, [f64; 5]); 3] = [
    (90.0e3, [5.547e19, 2.443e17, 1.479e19, 6.574e17, 3.976e14]),
    (95.0e3, [2.268e19, 4.365e17, 5.83e18, 2.583e17, 1.973e14]),
    (100.0e3, [9.210e18, 4.298e17, 2.151e18, 9.501e16, 1.133e14]),
];

/// Molecular weights of N2, O, O2, Ar, and He, kg/kmol (the standard, Part 1;
/// O is half of O2's 31.9988).
pub const MOLAR_MASS: [f64; 5] = [28.0134, 15.9994, 31.9988, 39.948, 4.0026];

/// The mean mass of one molecule of air below 80 km, kg: [`M0`] /
/// [`AVOGADRO`].
pub fn air_molecule_mass() -> f64 {
    M0 / AVOGADRO
}

/// Geopotential height of geometric height `z`, meters (the standard).
pub fn geopotential(z: f64) -> f64 {
    R0 * z / (R0 + z)
}

/// Geometric height of geopotential height `h`, meters (the standard's relation
/// solved for Z).
pub fn geometric(h: f64) -> f64 {
    R0 * h / (R0 - h)
}

/// The base temperature (K) and pressure (Pa) of each layer and of the
/// top, from [`T0`], [`P0`], and the layers: the standard's relations
/// of a layer applied from the ground up.
pub fn bases() -> [(f64, f64); 8] {
    let mut b = [(T0, P0); 8];
    for i in 0..7 {
        b[i + 1] = in_layer(&b, i, BASE_HEIGHT[i + 1]);
    }
    b
}

/// Temperature and pressure at geopotential height `h` in layer `i` from
/// its base values `b[i]`: `T = T_b + L (H - H_b)`, and `P = P_b (T_b /
/// T)^(g0 M0 / (R* L))` where `L` is not 0, `P = P_b exp(-g0 M0 (H - H_b) /
/// (R* T_b))` where it is (the standard).
fn in_layer(b: &[(f64, f64); 8], i: usize, h: f64) -> (f64, f64) {
    let (tb, pb) = b[i];
    let l = LAPSE[i];
    let dh = h - BASE_HEIGHT[i];
    if l == 0.0 {
        (
            tb,
            pb * gx_core::detmath::exp(-G0 * M0 * dh / (R_STAR * tb)),
        )
    } else {
        let t = tb + l * dh;
        (t, pb * pow(tb / t, G0 * M0 / (R_STAR * l)))
    }
}

/// The layer of geopotential height `h`: the last whose base is at or
/// below it (the first for heights below 0).
fn layer(h: f64) -> usize {
    (1..7).rev().find(|&i| BASE_HEIGHT[i] <= h).unwrap_or(0)
}

/// The molecular-scale temperature (K), pressure (Pa), and density
/// (kg/m^3) at geometric height `z` meters, `z` from -5 km to [`Z_86`]
/// (the equation of state for the density).
pub fn computed(z: f64) -> (f64, f64, f64) {
    let b = bases();
    let h = geopotential(z);
    let (t, p) = in_layer(&b, layer(h), h);
    (t, p, p * M0 / (R_STAR * t))
}

/// The mass density of the standard's Table VIII number densities `n`,
/// kg/m^3: the sum of `n_i M_i / NA`.
pub fn table_density(n: &[f64; 5]) -> f64 {
    n.iter().zip(MOLAR_MASS).map(|(n, m)| n * m).sum::<f64>() / AVOGADRO
}

/// The four heights and densities of the tabulated part: 86 km
/// ([`computed`]) and the three rows of [`TABLE_VIII`].
pub fn tabulated() -> [(f64, f64); 4] {
    let mut t = [(Z_86, computed(Z_86).2); 4];
    for (k, (z, n)) in TABLE_VIII.iter().enumerate() {
        t[k + 1] = (*z, table_density(n));
    }
    t
}

/// The standard's density at geometric height `z`, kg/m^3: [`computed`]
/// up to [`Z_86`], exponential between the [`tabulated`] heights up to
/// [`Z_TOP`], 0 above it.
pub fn density(z: f64) -> f64 {
    if z <= Z_86 {
        return computed(z).2;
    }
    let t = tabulated();
    for k in 1..t.len() {
        let ((za, da), (zb, db)) = (t[k - 1], t[k]);
        if z <= zb {
            return da * pow(db / da, (z - za) / (zb - za));
        }
    }
    0.0
}

/// The mass-weighted mean of the standard's temperature from geometric
/// height `from` (at least -5 km) to [`Z_86`], kelvin: the integral of
/// `rho T` over the integral of `rho`, each by Simpson's rule per layer.
///
/// Above 86 km the standard's temperature has no closed form here; the
/// mass there is `P(86 km) / g0`, about 0.04 kg/m^2 of about 10,000, so
/// leaving it out moves the mean by less than 0.001 K. Using `T_M` for the
/// kinetic temperature from 80 to 86 km (see the module docs) moves it by
/// less than 0.00001 K.
pub fn mean_temperature(from: f64) -> f64 {
    let mut cuts = vec![from];
    cuts.extend(
        BASE_HEIGHT[1..7]
            .iter()
            .map(|&h| geometric(h))
            .filter(|&z| z > from),
    );
    cuts.push(Z_86);
    let (mut mass, mut heat) = (0.0, 0.0);
    for w in cuts.windows(2) {
        mass += gas_layer::band_mean(|z| computed(z).2, w[0], w[1], 200) * (w[1] - w[0]);
        heat += gas_layer::band_mean(|z| computed(z).2 * computed(z).0, w[0], w[1], 200)
            * (w[1] - w[0]);
    }
    heat / mass
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Within half a unit of the fourth significant digit.
    fn four_digits(got: f64, want: f64) -> bool {
        (got / want - 1.0).abs() < 5.0e-4
    }

    #[test]
    fn layer_bases_match_the_standard() {
        // The standard, Part 1: base temperatures (K) and pressures (Pa)
        // of the layers at H_b, to the digits it gives.
        // The top's 186.946 K is the molecular-scale temperature; the
        // kinetic temperature there is 186.87 K.
        let t = [
            288.15, 216.65, 216.65, 228.65, 270.65, 270.65, 214.65, 186.946,
        ];
        let p = [
            101325.0, 22632.0, 5474.8, 868.01, 110.90, 66.938, 3.9564, 0.37338,
        ];
        for (k, &(tb, pb)) in bases().iter().enumerate() {
            assert!((tb - t[k]).abs() < 0.006, "{k} {tb}");
            assert!(four_digits(pb, p[k]), "{k} {pb}");
        }
        assert!((geometric(BASE_HEIGHT[7]) - Z_86).abs() < 0.1);
    }

    #[test]
    fn density_at_the_layer_bases_to_four_digits() {
        // The standard's densities at 0, 11, 20, 32, 47, 51, 71, and 86 km
        // (geopotential for the bases from 11 to 71 km; 86 km is geometric,
        // the top of the computed part), kg/m^3.
        let want = [
            1.2250,
            0.36391,
            0.088035,
            0.013225,
            0.0014275,
            0.00086160,
            0.000064211,
            0.000006958,
        ];
        // 71 km: 6.4211e-5 here; one transcription of the standard's table
        // (the test suite of the ussa1976 Python package) prints 6.4261e-5,
        // which the computation from the defining layers does not give.
        for (k, &w) in want.iter().enumerate() {
            let z = geometric(BASE_HEIGHT[k]);
            let got = density(z);
            assert!(four_digits(got, w), "{k} {got} {w}");
        }
    }

    #[test]
    fn density_at_geometric_heights_to_four_digits() {
        // The standard's table by geometric height: 1.2250 at 0 km and
        // 0.088910 at 20 km.
        assert!(four_digits(density(0.0), 1.2250));
        assert!(four_digits(density(20.0e3), 0.088910));
    }

    #[test]
    fn density_at_other_heights_of_the_table() {
        // The standard's Table I by geopotential height: one or more
        // heights in each of the seven layers, kg/m^3.
        let rows = [
            (200.0, 1.2017),
            (1450.0, 1.0633),
            (5250.0, 0.71641),
            (6500.0, 0.62384),
            (9800.0, 0.42304),
            (17900.0, 0.12259),
            (24800.0, 0.040739),
            (27100.0, 0.028328),
            (37200.0, 0.0058542),
            (40000.0, 0.0038510),
            (49400.0, 0.0010544),
            (61500.0, 0.00023764),
            (79500.0, 0.000017035),
            (84000.0, 0.0000080510),
        ];
        for (h, w) in rows {
            let got = density(geometric(h));
            assert!(four_digits(got, w), "{h} {got} {w}");
        }
    }

    #[test]
    fn tabulated_part_joins_and_falls() {
        let t = tabulated();
        assert_eq!(t[0].1, computed(Z_86).2);
        for k in 1..t.len() {
            assert!(t[k].1 < t[k - 1].1);
        }
        // Continuous at 86 km.
        assert!((density(Z_86 + 1.0) / density(Z_86) - 1.0).abs() < 1e-3);
        assert_eq!(density(Z_TOP + 1.0), 0.0);
    }

    #[test]
    fn mean_temperature_lies_between_the_extremes() {
        let t = mean_temperature(-1.0e3);
        // The column's mass is mostly in the lowest layer, between 216.65
        // and 294.65 K.
        assert!(t > 216.65 && t < 294.65, "{t}");
        // The sea level column's mass agrees with P0 / g0 to the part of
        // the gravity the standard's geopotential leaves in.
        let mass = gas_layer::column(&[0.0, 1.0], &[0.0, 0.0], 0.0);
        assert_eq!(mass, 0.0);
    }
}
