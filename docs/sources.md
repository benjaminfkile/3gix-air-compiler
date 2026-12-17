# Sources

Every number in the modules, where it comes from, and how it is used.
Units are SI unless a source gives another; the code converts where it
reads a number.

## Layer `air` (crates/air-module)

### U.S. Standard Atmosphere 1976 (`standard.rs`)

U.S. Standard Atmosphere, 1976, NOAA-S/T 76-1562, NOAA, NASA, and the U.S.
Air Force, U.S. Government Printing Office, Washington, 1976.

| Constant | Value | From |
|---|---|---|
| `G0` | 9.80665 m/s^2 | Part 1, defining constants: g0 |
| `R0` | 6356766 m | Part 1: r0, the radius for geopotential height |
| `R_STAR` | 8.31432e3 J/(kmol K) | Part 1: R* |
| `M0` | 28.9644 kg/kmol | Part 1: M0, mean molecular weight below 80 km |
| `AVOGADRO` | 6.022169e26 per kmol | Part 1: NA |
| `P0` | 101325 Pa | Part 1: P0 |
| `T0` | 288.15 K | Part 1: T0 |
| `BASE_HEIGHT` | 0, 11, 20, 32, 47, 51, 71, 84.852 km geopotential | Part 1: the defining layers, H_b |
| `LAPSE` | -6.5, 0, 1.0, 2.8, 0, -2.8, -2.0 K/km | Part 1: the defining layers, L_M,b |
| `TABLE_VIII` | number densities of N2, O, O2, Ar, He at 90, 95, 100 km | Table VIII |
| `MOLAR_MASS` | N2 28.0134, O2 31.9988, Ar 39.948, He 4.0026 kg/kmol; O half of O2 | Part 1: molecular weights of the species |

Up to 86 km the density is computed from the defining layers: the
temperature of each layer `T = T_b + L (H - H_b)`, the pressure by the
standard's hydrostatic relations (a power of `T_b / T` where `L` is not 0,
an exponential where it is), the density `P M0 / (R* T)`, and geopotential
height `H = r0 Z / (r0 + Z)` from geometric height `Z`. No density is
typed in. From 86 to 100 km the density is the mass density of the Table
VIII rows (`sum n_i M_i / NA`), exponential between 86, 90, 95, and 100 km.
The Table VIII rows were read from the transcription in the test suite of
the `ussa1976` Python package (Y. Nollet), which cites the standard's
Table VIII, pages 210 to 215; their sums give 3.4163e-6, 1.3935e-6, and
5.6044e-7 kg/m^3 at 90, 95, and 100 km.

The standard's zero is mean sea level; the module uses the heights as
heights above the reference ellipsoid, from which mean sea level departs
by about 100 m at most.

Test references (`standard.rs` tests), all the standard's:

- Layer bases, Part 1: base temperatures 288.15, 216.65, 216.65, 228.65,
  270.65, 270.65, 214.65 K and 186.946 K (the molecular-scale temperature
  at 84.852 km; the kinetic temperature there is 186.87 K); base pressures
  101325, 22632, 5474.8, 868.01, 110.90, 66.938, 3.9564, 0.37338 Pa.
- Densities at the layer bases (Table I by geopotential height, and 86 km
  geometric): 1.2250, 0.36391, 0.088035, 0.013225, 0.0014275, 0.00086160,
  0.000064211, 0.000006958 kg/m^3. The A1 brief gives 1.2250, 0.36391 (11
  km), and 0.088910 (20 km); 0.088910 is the density at 20 km geometric
  height and is tested there. At 71 km the `ussa1976` transcription prints
  6.4261e-5; the computation from the defining layers gives 6.4211e-5,
  which the test uses. To be checked against the printed table.
- Densities at fourteen geopotential heights in the seven layers (Table I,
  from the same transcription): 200 m 1.2017, 1450 m 1.0633, 5250 m
  0.71641, 6500 m 0.62384, 9800 m 0.42304, 17900 m 0.12259, 24800 m
  0.040739, 27100 m 0.028328, 37200 m 0.0058542, 40000 m 0.0038510, 49400 m
  0.0010544, 61500 m 0.00023764, 79500 m 0.000017035, 84000 m 0.0000080510
  kg/m^3.

The temperature of the gas tile is the mass-weighted mean of the
standard's molecular-scale temperature from -1 km to 86 km: 254.77 K. The
mass above 86 km (about 0.04 kg/m^2 of about 10,000) is left out, and
from 80 to 86 km the kinetic temperature differs from the molecular-scale
one by at most four parts in ten thousand; together they move the mean by
less than 0.001 K.

### Heights

32 heights from -1 km to 100 km, placed by the greedy rule (from each
height, the highest next height whose exponential stays within the bound)
at the least bound 32 heights reach, then rounded to whole meters. The
largest error of the format's exponential rule against the standard,
measured on a 25 m grid, is 1.81e-3, at 95 km. One part in a thousand
needs 40 heights by the same rule.

### Rayleigh scattering (`rayleigh.rs`)

A. Bucholtz, "Rayleigh-scattering calculations for the terrestrial
atmosphere", Applied Optics 34(15), 2765 to 2773, 1995, Table 3: the
total Rayleigh cross section of standard air,
`sigma = A lambda^-(B + C lambda + D / lambda)`, `sigma` in cm^2,
`lambda` in um.

| Range | A (cm^2) | B | C | D |
|---|---|---|---|---|
| 0.2 to 0.5 um | 3.01577e-28 | 3.55212 | 1.35579 | 0.11563 |
| above 0.5 um | 4.01061e-28 | 3.99668 | 1.10298e-3 | 2.71393e-2 |

The coefficients were read from PNNL-16854 (Pacific Northwest National
Laboratory, 2007), section 3.1.1, which reproduces Bucholtz's table, and
agree with the A coefficients other works quote from it.

The attenuation of a band is the flat mean of `sigma` over the band (each
wavelength weighted alike, Simpson's rule on 400 intervals) divided by the
mean mass of an air molecule, `M0 / NA` = 4.8096e-26 kg. Bands: 600 to
700, 500 to 600, 400 to 500 nm (the A1 brief).

| Band | Attenuation (m^2/kg) | Vertical optical depth from 0 m |
|---|---|---|
| 600 to 700 nm | 4.8487e-6 | 0.0502 |
| 500 to 600 nm | 9.6440e-6 | 0.0998 |
| 400 to 500 nm | 2.2331e-5 | 0.2310 |

At single wavelengths, at the standard's sea level density 1.2250 kg/m^3:
4.847e-6, 1.148e-5, and 2.873e-5 per meter at 680, 550, and 440 nm; the
vertical optical depth at 550 nm is 0.0970.

## Layer `air-ozone` (crates/ozone-module)

### Profile

G. P. Anderson, S. A. Clough, F. X. Kneizys, J. H. Chetwynd, and E. P.
Shettle, "AFGL atmospheric constituent profiles (0 to 120 km)",
AFGL-TR-86-0110, Air Force Geophysics Laboratory, 1986: the U.S. standard
(mid-latitude) profile, as distributed in the file `afglus.dat` of the
libRadtran package, version 2.0.6, directory `data/atmmod`. `PROFILE`
holds every row from 0 to 100 km: height, ozone number density (cm^-3),
and temperature (K), as printed. The peak is 4.894e12 cm^-3 at 22 km; the
column of the whole profile above 0 is 344.2 Dobson units, that of the 32
heights of the gas tile 344.3.

### Constants

| Constant | Value | From |
|---|---|---|
| `OXYGEN_WEIGHT` | 15.9994 g/mol | IUPAC standard atomic weight of oxygen (the value the 1976 standard uses) |
| `AVOGADRO` | 6.02214076e23 per mol | CODATA 2018, exact |
| `DOBSON` | 1e-5 m times 2.686780111e25 m^-3 | the Dobson unit: 10 um of gas at 273.15 K and 101325 Pa; the Loschmidt constant, CODATA 2018 |

### Cross sections

A. Serdyuchenko, V. Gorshelev, M. Weber, W. Chehade, and J. P. Burrows,
"High spectral resolution ozone absorption cross-sections, Part 2:
Temperature dependence", Atmospheric Measurement Techniques 7, 625 to 636,
2014. Data file `SerdyuchenkoGorshelev5digits.dat` of the University of
Bremen (IUP, molecular spectroscopy group), created 2012-03-05: vacuum
wavelength on a 0.01 nm grid and cross sections at eleven temperatures
from 193 to 293 K.

The module uses the 223 K column, the one nearest the profile's
ozone-weighted mean temperature (225.4 K). Each band's mean is the
trapezoid integral over the band's ends divided by its width;
`scripts/band-means.py FILE` recomputes them for every column. The 0.14 nm
between vacuum and air wavelengths is left out.

| Band | Mean cross section (cm^2) | Attenuation (m^2/kg) | Vertical optical depth from 0 m |
|---|---|---|---|
| 600 to 700 nm | 2.66294e-21 | 3.3411 | 0.0246 |
| 500 to 600 nm | 3.25610e-21 | 4.0853 | 0.0301 |
| 400 to 500 nm | 3.05048e-22 | 0.38273 | 0.0028 |

The temperature of the gas tile is the profile's temperature weighted by
mass, 225.40 K.

## Not from a source

- `gas_layer::ROOT_EXTENT`, 2e7 m: the edge of the root cube under which
  the empty sections of cell keys are placed. The layers read no inputs
  and so do not know the frame's; an empty section holds no matter and
  the hub only checks that it is empty. The value is the core library's
  example gas module's.
