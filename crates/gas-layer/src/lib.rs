//! What the two modules of this repository share: the answers of a sheet
//! layer whose gas is the same over the whole frame, the three bands, band
//! means, and columns.
//!
//! Implements the part of `client-compute.md` section 2.2 (a sheet layer
//! that answers surface keys with gas tiles) and `matter-format.md`
//! section 14 (gas tiles) that does not depend on the gas:
//!
//! - [`answer`]: what a sheet layer answers for every key. A surface key
//!   of level 0 gets the gas tile, a surface key of level 1 or deeper the
//!   empty gas tile flagged ENDS (section 14.6: the six level 0 tiles hold
//!   everything), a cell key the empty section, `registry` the empty
//!   registry, and a frame key the empty frame record.
//! - [`uniform_tile`]: a gas tile with the same densities at every vertex.
//! - [`BANDS_NM`] and [`band_mean`]: the three bands and the flat mean of
//!   a function of wavelength over one.
//! - [`column`]: the mass of gas above a height per square meter, read
//!   with the format's rule between heights (section 14.3).
//! - [`pow`]: `x^y` from the core library's deterministic `exp` and `ln`.
//! - `conformance` (native only): the conformance vectors of a module.
//!
//! Everything is a function of its arguments alone and uses only `+`, `-`,
//! `*`, `/`, and `gx_core::detmath`, so the bytes are the same natively
//! and in WebAssembly (core docs/determinism.md).

#![warn(missing_docs)]

#[cfg(not(target_arch = "wasm32"))]
pub mod conformance;

use gx_core::detmath;
use gx_core::frame_record::{self, FrameRecord};
use gx_core::gas::{self, GasTile, BANDS, VERTEX_COUNT};
use gx_core::key::{ChunkKey, SurfaceKey};
use gx_core::matter::{self, Compression, Section};
use gx_core::registry::{self, Registry};
use gx_core::units::Meters;

/// Edge of the root cube the empty sections of cell keys are placed
/// under, meters. The layers read no inputs, so they do not know the
/// frame's root extent; an empty section holds no matter and the hub's
/// check of a sheet layer only requires it to be empty
/// (`gx_core::validate_for_kind`). The value is the one the core library's
/// example gas module uses.
pub const ROOT_EXTENT: f64 = 2.0e7;

/// The three bands of the format, long to short wavelength, as (shortest,
/// longest) wavelength in nanometers: 600 to 700, 500 to 600, and 400 to
/// 500 nm (the A1 brief; `matter-format.md` names the bands long to
/// short wavelength).
pub const BANDS_NM: [(f64, f64); BANDS] = [(600.0, 700.0), (500.0, 600.0), (400.0, 500.0)];

/// The answer of the layer to `key`: the gas tile `tile(key)` for a
/// surface key of level 0, compressed with zstd; the empty gas tile
/// flagged ENDS for a surface key of level 1 or deeper; the empty section
/// under [`ROOT_EXTENT`] for a cell key; the empty registry; the empty
/// frame record. Every frame is answered alike: the layer config decides
/// which frames the layer is attached to.
pub fn answer(
    key: &ChunkKey,
    tile: impl FnOnce(&SurfaceKey) -> GasTile,
) -> Result<Vec<u8>, String> {
    match key {
        ChunkKey::Registry => Ok(registry::encode(&Registry::empty())),
        ChunkKey::Frame(id) => Ok(frame_record::encode(&FrameRecord::empty(*id))),
        ChunkKey::Cell(cell) => {
            let g = cell.geometry(Meters::new(ROOT_EXTENT));
            let s = Section::empty(*cell, g.origin, g.edge).map_err(|e| e.to_string())?;
            Ok(matter::encode(&s, Compression::None))
        }
        ChunkKey::Surface(s) if s.level > 0 => Ok(gas::encode_empty_ends(s)),
        ChunkKey::Surface(s) => Ok(gas::encode(&tile(s), Compression::Zstd)),
    }
}

/// The fields of a gas that is the same at every vertex.
#[derive(Clone, Debug, PartialEq)]
pub struct Profile {
    /// Heights, meters above the reference ellipsoid, strictly ascending.
    pub heights: Vec<f64>,
    /// Density at each height, kilograms per cubic meter.
    pub density: Vec<f64>,
    /// Mass attenuation per band, long to short wavelength, square meters
    /// per kilogram.
    pub attenuation: [f64; BANDS],
    /// Share of the extinction that is scattering, per band.
    pub albedo: [f64; BANDS],
    /// The number `g` of the scattering law (`matter-format.md` 14.4).
    pub forward: f64,
    /// The temperature the gas radiates at, kelvin.
    pub temperature: f64,
}

/// The gas tile of `key` holding `p` at every vertex, every value rounded
/// to `f32` once.
pub fn uniform_tile(key: &SurfaceKey, p: &Profile) -> GasTile {
    GasTile {
        key: *key,
        attenuation: p.attenuation.map(|a| a as f32),
        albedo: p.albedo.map(|a| a as f32),
        forward: p.forward as f32,
        temperature: p.temperature as f32,
        heights: p.heights.iter().map(|&h| h as f32).collect(),
        density: p
            .density
            .iter()
            .flat_map(|&d| std::iter::repeat_n(d as f32, VERTEX_COUNT))
            .collect(),
    }
}

/// `x^y` for `x` above 0: `exp(y ln x)` with [`detmath`].
pub fn pow(x: f64, y: f64) -> f64 {
    detmath::exp(y * detmath::ln(x))
}

/// The flat mean of `f` over wavelengths `lo` to `hi` (any unit), by
/// Simpson's rule on `2 n` intervals: `(1 / (hi - lo))` times the integral
/// of `f` from `lo` to `hi`.
pub fn band_mean(f: impl Fn(f64) -> f64, lo: f64, hi: f64, n: usize) -> f64 {
    let m = 2 * n;
    let step = (hi - lo) / m as f64;
    let mut sum = f(lo) + f(hi);
    for k in 1..m {
        let w = if k % 2 == 1 { 4.0 } else { 2.0 };
        sum += w * f(lo + step * k as f64);
    }
    sum * step / 3.0 / (hi - lo)
}

/// The mass per square meter of the gas above height `from` meters, read
/// as `matter-format.md` 14.3 reads it: the first density below the first
/// height, the exponential through two stored values between heights (the
/// straight line when either is 0), nothing above the last height. Each
/// step between heights is integrated exactly:
/// `(h_b - h_a) (d_a - d_b) / ln(d_a / d_b)`.
pub fn column(heights: &[f64], density: &[f64], from: f64) -> f64 {
    let mut total = 0.0;
    if let (Some(&h0), Some(&d0)) = (heights.first(), density.first()) {
        if from < h0 {
            total += (h0 - from) * d0;
        }
    }
    for k in 1..heights.len() {
        let (mut ha, hb) = (heights[k - 1], heights[k]);
        let (mut da, db) = (density[k - 1], density[k]);
        if hb <= from {
            continue;
        }
        if ha < from {
            // Start the step at `from`, on the same exponential.
            let t = (from - ha) / (hb - ha);
            da = if da > 0.0 && db > 0.0 {
                da * pow(db / da, t)
            } else {
                da + (db - da) * t
            };
            ha = from;
        }
        total += if da > 0.0 && db > 0.0 && da != db {
            (hb - ha) * (da - db) / detmath::ln(da / db)
        } else {
            (hb - ha) * 0.5 * (da + db)
        };
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;
    use gx_core::gas::Gas;
    use gx_core::validate::LayerKind;
    use gx_core::validate_for_kind;

    fn profile() -> Profile {
        Profile {
            heights: vec![-5.0e2, 0.0, 3.0e3, 9.0e3],
            density: vec![2.0, 1.5, 0.5, 0.0],
            attenuation: [1.0, 2.0, 3.0],
            albedo: [0.5, 0.75, 1.0],
            forward: 0.25,
            temperature: 150.0,
        }
    }

    #[test]
    fn answers_every_key_as_a_sheet_layer() {
        let p = profile();
        for key in [
            "registry",
            "frame-7",
            "7-1-0-1-0",
            "s-7-0-0-0-0",
            "s-7-5-0-0-0",
            "s-7-4-1-1-0",
            "s-3-2-6-30-33",
        ] {
            let k: ChunkKey = key.parse().unwrap();
            let b = answer(&k, |s| uniform_tile(s, &p)).unwrap();
            assert_eq!(
                validate_for_kind(key, &b, LayerKind::Sheet),
                Ok(()),
                "{key}"
            );
            if let ChunkKey::Surface(s) = k {
                let g = gas::decode(&s, &b).unwrap();
                if s.level == 0 {
                    assert_eq!(g, Gas::Tile(Box::new(uniform_tile(&s, &p))));
                } else {
                    assert_eq!(g, Gas::Empty { key: s, ends: true });
                }
            }
        }
    }

    #[test]
    fn simpson_is_exact_for_cubics() {
        let m = band_mean(|x| x * x * x - 2.0 * x, 1.0, 3.0, 3);
        // (1/2) [x^4/4 - x^2] from 1 to 3 = (1/2)(20 - 8) = 6.
        assert!((m - 6.0).abs() < 1e-12, "{m}");
    }

    #[test]
    fn column_follows_the_rule_of_the_format() {
        let p = profile();
        let t = uniform_tile(&SurfaceKey::new(7, 0, 0, 0, 0).unwrap(), &p);
        // A fine sum of the core library's reading.
        let (from, top) = (-1.0e3, 9.0e3);
        let n = 200_000;
        let dh = (top - from) / n as f64;
        let fine: f64 = (0..n)
            .map(|k| gas::density_at(&t, 3.0, 7.0, from + dh * (k as f64 + 0.5)) * dh)
            .sum();
        let exact = column(&p.heights, &p.density, from);
        assert!((fine / exact - 1.0).abs() < 1e-6, "{fine} {exact}");
        // From a height between two stored heights.
        let part = column(&p.heights, &p.density, 1.0e3);
        let m = 100_000;
        let dh = (3.0e3 - 1.0e3) / m as f64;
        let fine: f64 = (0..m)
            .map(|k| gas::density_at(&t, 0.0, 0.0, 1.0e3 + dh * (k as f64 + 0.5)) * dh)
            .sum::<f64>()
            + 0.5 * 0.5 * 6.0e3;
        assert!((fine / part - 1.0).abs() < 1e-6, "{fine} {part}");
    }

    #[test]
    fn pow_matches_repeated_products() {
        assert!((pow(1.7, 3.0) - 1.7 * 1.7 * 1.7).abs() < 1e-14);
        assert!((pow(2.0, 0.5) - 2.0f64.sqrt()).abs() < 1e-15);
    }
}
