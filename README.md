# 3gix-air-compiler

A 3GIX compiler that builds the gas lying over one frame as gas tile
layers (`matter-format.md` section 14, `client-compute.md` 2.2 in the
3GIXHub architecture docs). It reads no source tiles and no inputs: each
module is a function of the key alone. The gas is the same all over the
frame: the six level 0 gas tiles hold everything and every surface key of
level 1 or deeper answers with the empty gas tile flagged ENDS.

This repository holds no data.

## Layers

- `air` (`crates/air-module`): the gas of the U.S. Standard Atmosphere
  1976. The density is computed from the standard's defining layers up to
  86 km and taken from its tabulated number densities from 86 to 100 km,
  at 32 heights from 1 km below zero to 100 km. Rayleigh scattering by
  Bucholtz's (1995) cross section, averaged over each band and divided by
  the mass of an air molecule; albedo 1, forward 0 (the format's law at
  `g = 0` is Rayleigh's); the temperature the mass-weighted mean of the
  standard's.
- `air-ozone` (`crates/ozone-module`): ozone of the AFGL U.S. standard
  mid-latitude profile (Anderson and others, 1986), which absorbs in the
  Chappuis band by the cross sections of Serdyuchenko and others (2014) at
  223 K, averaged over each band; albedo 0, forward 0.

Heights are meters above the reference ellipsoid; the sources' zero is
mean sea level, within about 100 m of it. Every number, its source, and
how it is used are in [docs/sources.md](docs/sources.md).

`crates/gas-layer` is what the two share: the answers of a sheet layer
whose gas is the same everywhere, band means, columns, and the
conformance vectors.

## Left out

Haze, dust, clouds, water vapor, and everything that changes with the
weather, the season, the place, or the time of day. Absorption by the
other gases of air. The air layer's Rayleigh scattering is that of dry
air of the standard's composition.

## Building and checking

- `sh scripts/build-module.sh` builds `target/module/air.wasm` and
  `target/module/ozone.wasm` and prints their sizes and hashes.
- `sh scripts/ci.sh` runs format, clippy, the zstd pin, the module build,
  the core library's determinism harness over `conformance/air` and
  `conformance/ozone` natively and under Node, the vectors check, the
  dash check, and the tests, and prints `ci ok`.
- `cargo run -p air-module -- describe` (or `ozone-module`) prints the
  heights, densities, attenuations, temperature, and optical depths.
- `cargo run -p air-module -- conformance write conformance/air`
  regenerates the vectors (likewise `ozone-module` into
  `conformance/ozone`).
- `python3 scripts/band-means.py FILE` recomputes the ozone cross
  sections from the Serdyuchenko and Gorshelev data file.

## Publishing

`sh scripts/publish.sh [air | ozone]` uploads a module and puts its layer
(`air` or `air-ozone`): a sheet layer attached to frame `GX_FRAME_ID`
(default 4), not exclusive, `usesOrigin` false, `spanSeconds` 0, no
source manifest, no inputs, max depth 21. It reads `GX_HUB_URL`,
`GX_API_KEY`, and `GX_SPACE_ID` from the environment.
