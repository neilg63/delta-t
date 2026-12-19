[![mirror](https://img.shields.io/badge/mirror-github-blue)](https://github.com/neilg63/delta-t)
[![crates.io](https://img.shields.io/crates/v/delta-t.svg)](https://crates.io/crates/delta-t)
[![docs.rs](https://docs.rs/delta-t/badge.svg)](https://docs.rs/delta-t)

# Delta T

ΔT is the difference between Terrestrial Time (TT) and Universal Time (UT). This crate gives ΔT for any date from the observed record and published historical models, and a Julian Day type for Terrestrial Time, `JdTt`, built from the `JdUt` of [julian_day_converter](https://crates.io/crates/julian_day_converter).

- **Universal Time** follows the rotation of the Earth, which is irregular and slowing. Civil date-times are in it, to within a second.
- **Terrestrial Time** is uniform. Planetary ephemerides and the precession and nutation series are computed in it.
- **ΔT = TT − UT** is measured, not computed: about 69 seconds now, half an hour in the year 1000, hours in antiquity.

A Julian Day in one scale passed where the other is expected compiles, and gives an answer that is slightly wrong. Two types make that a compile error.

## Installation

```toml
[dependencies]
delta-t = "0.1"
```

The only dependency is `julian_day_converter` with its `jd_ut` feature, which brings no date-time library. `JdUt` is re-exported, so one import serves. To build a `JdUt` from Chrono or Jiff date-times, add `julian_day_converter` to your own manifest with its `chrono` or `jiff` feature: it is the same type.

| Feature | Adds |
|---|---|
| `historical` | ΔT before the observed table, back to 720 BC, from models fitted to the historical record of eclipses. Without it the supported range begins in 1657 |
| `serde` | `JdTt` (and `JdUt`) read and written as bare numbers; `DeltaTBasis` as a snake_case string |

## Use

```rust
use delta_t::{DeltaT, DeltaTBasis, JdTt, JdUt, ObservedDeltaT};

// 2000-01-01T12:00 UT
let ut = JdUt(2_451_545.0);

// ΔT in seconds
let seconds = ObservedDeltaT.seconds(ut);
assert!((seconds - 63.83).abs() < 0.01);

// Terrestrial Time, and back
let tt = JdTt::from_ut(ut);
assert!((tt.days_ahead_of(ut) * 86_400.0 - seconds).abs() < 1e-4);
assert!((tt.to_ut().0 - ut.0).abs() < 1e-8);

// What the value rests on
assert_eq!(ObservedDeltaT::basis(ut), DeltaTBasis::Observed);
assert_eq!(ObservedDeltaT::basis(ut.add_days(40_000.0)), DeltaTBasis::Forecast);
assert_eq!(ObservedDeltaT::basis(ut.add_days(100_000.0)), DeltaTBasis::Extrapolated);

// A moment in Terrestrial Time far from any observation has no Universal Time
assert!(JdTt::new(2_451_545.0).try_to_ut().is_ok());
assert!(JdTt::new(2_451_545.0 + 100_000.0).try_to_ut().is_err());
```

### `JdTt`

| Method | Gives |
|---|---|
| `JdTt::new(jd)` | a Julian Day already in Terrestrial Time |
| `JdTt::from_ut(jd)` | Terrestrial Time for a `JdUt`, by the observed record |
| `JdTt::from_ut_with(jd, model)` | the same by a model of your choice |
| `to_ut()`, `to_ut_with(model)` | back to Universal Time, to well within a millisecond |
| `try_to_ut()`, `try_to_ut_with(model)` | the same, or an error outside the model's supported range |
| `days_ahead_of(jd)` | the difference from a `JdUt` in days |
| `add_days(days)`, `days_since(earlier)` | arithmetic in days |
| `centuries_since_j2000()` | Julian centuries of 36 525 days since J2000.0: the `T` of precession and nutation series |
| `seconds_since_j2000()` | the time argument of the JPL ephemeris files, to within 2 ms |

## Where the values come from

`ObservedDeltaT` is the default model:

| Dates | Source | Basis |
|---|---|---|
| 720 BC to 1657, with the `historical` feature | the spline of Morrison, Stephenson, Hohenkerk & Zawilski, *Addendum 2020 to "Measurement of the Earth's rotation: 720 BC to AD 2015"*, Proc. R. Soc. A 477 (2021), [doi:10.1098/rspa.2020.0776](https://doi.org/10.1098/rspa.2020.0776), fitted to the historical record of eclipses and occultations; coefficients as published by HM Nautical Almanac Office (Table S15, version 2020) | `Historical` |
| 1657 to the end of the table | values of the US Naval Observatory, half-yearly to 1972 and monthly since (public domain) | `Observed` |
| the next 100 years | a pre-calculated parabola (`src/future_table.rs`): the last observed value carried forward at the last year's rate of change, with the acceleration of the long-term parabola | `Forecast` |
| any other date | the same formulas carried on | `Extrapolated` |

The sources are joined without a step. `ObservedDeltaT::basis(jd)` says which row a date falls in, and `table_span()` and `table_end()` how far the observed values reach.

## The supported range

The first three rows are the supported range: `ObservedDeltaT::range()`, or `year_range()` in decimal years. It runs from 1657, or 720 BC with the `historical` feature, to a century past the last observed value.

- **From Universal Time**, a value is given for any date. Outside the range it is the long-term trend alone, with a basis of `Extrapolated`: nothing was ever observed to check it against, and it may be wrong by hours, or days in the remote past.
- **From Terrestrial Time**, `try_to_ut()` gives an error outside the range. A Universal Time made from a guess would look exact and not be. `to_ut()` does not check.

A model of your own has no limits unless its `DeltaT::range` gives some.

How far to trust a value:

- **About 1960 to the end of the table:** measured, good to a small fraction of a second.
- **1657 to 1960:** observed with the instruments of the day. Other reconstructions differ by seconds, more in the earliest decades.
- **720 BC to 1657:** an estimate from eclipse records. Its authors put the uncertainty at a few seconds around 1600, some tens of seconds around 1000, and several minutes in antiquity.
- **After the table:** a forecast. The rotation of the Earth cannot be predicted, and the error grows with every year: published forecasts for 2100 differ by more than a minute.

One second of ΔT moves the Moon by about half a second of arc.

## A model of your own

Anything with the `DeltaT` trait is a model:

```rust
use delta_t::{DeltaT, JdTt, JdUt};

/// A fixed ΔT, as for a test.
struct Fixed(f64);

impl DeltaT for Fixed {
    fn seconds(&self, _: JdUt) -> f64 {
        self.0
    }
}

let ut = JdUt(2_451_545.0);
let tt = JdTt::from_ut_with(ut, Fixed(60.0));
assert!((tt.days_ahead_of(ut) * 86_400.0 - 60.0).abs() < 1e-4);
assert!((tt.to_ut_with(Fixed(60.0)).0 - ut.0).abs() < 1e-9);
```

A reference to a model is also a model, so one can be passed without giving it up.

## Universal Time here

`JdUt` is taken as UT1, the rotation of the Earth. A civil time in UTC is within 0.9 seconds of it, and this crate does not make that correction: it has no table of leap seconds.
