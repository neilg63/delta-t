//! The observed record of ΔT, continued into the past by published models and into the
//! future by the present trend.

use julian_day_converter::JdUt;

use crate::future_table::FUTURE_SPLINE;
use crate::observed_table::OBSERVED_DELTA_T as TABLE;
use crate::DeltaT;

/// ΔT as observed, where it has been, and the best published estimate elsewhere:
///
/// | Dates | Source | Basis |
/// |---|---|---|
/// | 720 BC to 1657 (feature `historical`) | the spline of Morrison, Stephenson, Hohenkerk & Zawilski (*Addendum 2020 to "Measurement of the Earth's rotation: 720 BC to AD 2015"*, Proc. R. Soc. A, 2021), fitted to the historical record of eclipses and occultations | `Historical` |
/// | 1657 to the end of the table | values of the US Naval Observatory: half-yearly to 1972, monthly since | `Observed` |
/// | the next 100 years | a pre-calculated parabola: the last observed value carried forward at the last year's rate of change, with the acceleration of the long-term parabola | `Forecast` |
/// | any other date | the same formulas carried on: the parabola before, the forecast after | `Extrapolated` |
///
/// The first three rows are the supported range, [`ObservedDeltaT::range`]. The sources are
/// joined without a step. Outside the range a value is still given, since the formulas have
/// no end, but nothing was ever observed to check it against: [`crate::JdTt::try_to_ut`]
/// refuses to use it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ObservedDeltaT;

/// What a value of ΔT rests on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(rename_all = "snake_case"))]
pub enum DeltaTBasis {
    /// A model fitted to historical records, before the first observed value.
    Historical,
    /// Interpolated between observed values.
    Observed,
    /// Within a century after the last observed value: an estimate that grows less sure
    /// with every year.
    Forecast,
    /// Outside the supported range: the long-term trend alone, with nothing observed
    /// within reach.
    Extrapolated,
}

impl DeltaTBasis {
    /// The key of the basis: `historical`, `observed`, `forecast` or `extrapolated`.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Historical => "historical",
            Self::Observed => "observed",
            Self::Forecast => "forecast",
            Self::Extrapolated => "extrapolated",
        }
    }
}

/// How many years past the last observed value the forecast runs.
pub const FORECAST_YEARS: f64 = 100.0;

/// The year the historical models begin: the first of the eclipse records they rest on.
#[cfg(feature = "historical")]
const HISTORICAL_FROM_YEAR: f64 = -720.0;

impl ObservedDeltaT {
    /// The decimal years of the first and last observed values.
    pub fn table_span() -> (f64, f64) {
        (TABLE[0].0, TABLE[TABLE.len() - 1].0)
    }

    /// The moment of the last observed value, after which ΔT is a forecast.
    pub fn table_end() -> JdUt {
        JdUt(julian_day_of(Self::table_span().1))
    }

    /// The decimal years the model is supported between: from the first observed value, or
    /// 720 BC with the `historical` feature, to the end of the forecast.
    pub fn year_range() -> (f64, f64) {
        let (first, last) = Self::table_span();
        #[cfg(feature = "historical")]
        let first = HISTORICAL_FROM_YEAR.min(first);
        (first, last.max(FUTURE_SPLINE[FUTURE_SPLINE.len() - 1].1))
    }

    /// The moments the model is supported between: see [`ObservedDeltaT::year_range`].
    pub fn range() -> (JdUt, JdUt) {
        let (first, last) = Self::year_range();
        (JdUt(julian_day_of(first)), JdUt(julian_day_of(last)))
    }

    /// Whether a moment is within the supported range.
    pub fn covers(jd: JdUt) -> bool {
        let (start, end) = Self::range();
        jd.0 >= start.0 && jd.0 <= end.0
    }

    /// What ΔT at a moment rests on.
    pub fn basis(jd: JdUt) -> DeltaTBasis {
        let year = decimal_year(jd.0);
        let (first, last) = Self::table_span();
        if !Self::covers(jd) {
            DeltaTBasis::Extrapolated
        } else if year < first {
            DeltaTBasis::Historical
        } else if year > last {
            DeltaTBasis::Forecast
        } else {
            DeltaTBasis::Observed
        }
    }

    /// ΔT in seconds for a Julian Day in Universal Time given as a bare number.
    pub fn seconds_at(jd_ut: f64) -> f64 {
        let year = decimal_year(jd_ut);
        let (first_year, first_value) = TABLE[0];
        let (last_year, _) = TABLE[TABLE.len() - 1];
        if year <= first_year {
            // Join the earlier model to the table, fading the small step out over a century.
            let step = first_value - before_table(first_year);
            return before_table(year) + step * (1.0 - (first_year - year) / 100.0).max(0.0);
        }
        if year >= last_year {
            // The pre-calculated forecast; past its end, the same curve carried on.
            return spline(&FUTURE_SPLINE, year);
        }
        interpolate(&TABLE, year)
    }
}

impl DeltaT for ObservedDeltaT {
    fn seconds(&self, jd: JdUt) -> f64 {
        Self::seconds_at(jd.0)
    }

    fn range(&self) -> Option<(JdUt, JdUt)> {
        Some(Self::range())
    }
}

/// Decimal year for a Julian Day, as the table is laid out.
fn decimal_year(jd: f64) -> f64 {
    2000.0 + (jd - 2_451_544.5) / 365.2425
}

/// The Julian Day of a decimal year: the inverse of [`decimal_year`].
fn julian_day_of(year: f64) -> f64 {
    2_451_544.5 + (year - 2000.0) * 365.2425
}

/// The value at `x` on the straight line between the entries either side of it.
fn interpolate(table: &[(f64, f64)], x: f64) -> f64 {
    let i = table.partition_point(|&(tx, _)| tx <= x).clamp(1, table.len() - 1);
    let (x0, v0) = table[i - 1];
    let (x1, v1) = table[i];
    v0 + (v1 - v0) * (x - x0) / (x1 - x0)
}

/// The value of a spline at a year: the cubic of the segment the year falls in, or of the
/// nearest segment for a year outside them all.
fn spline(segments: &[(f64, f64, [f64; 4])], year: f64) -> f64 {
    let (from, to, c) = segments.iter().rev().find(|(from, ..)| year >= *from).copied().unwrap_or(segments[0]);
    let t = (year - from) / (to - from);
    c[0] + t * (c[1] + t * (c[2] + t * c[3]))
}

/// Long-term parabola of Morrison & Stephenson (2004): ΔT ≈ −20 + 32 u², u = (y − 1820)/100.
fn parabola(year: f64) -> f64 {
    let u = (year - 1820.0) / 100.0;
    -20.0 + 32.0 * u * u
}

/// ΔT in seconds before the observed table. With the `historical` feature, the spline of
/// Morrison, Stephenson, Hohenkerk & Zawilski (2021) back to 720 BC, and before that the
/// long-term parabola, joined to the spline by fading the step out over a century. Without
/// the feature, the parabola alone.
#[cfg(feature = "historical")]
fn before_table(year: f64) -> f64 {
    use crate::historical_table::HISTORICAL_SPLINE;
    let spline = |year: f64| spline(&HISTORICAL_SPLINE, year);
    if year >= HISTORICAL_FROM_YEAR {
        return spline(year);
    }
    let step = spline(HISTORICAL_FROM_YEAR) - parabola(HISTORICAL_FROM_YEAR);
    parabola(year) + step * (1.0 - (HISTORICAL_FROM_YEAR - year) / 100.0).max(0.0)
}

#[cfg(not(feature = "historical"))]
fn before_table(year: f64) -> f64 {
    parabola(year)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The forecast is pre-calculated from the end of the observed table, and has to be
    /// calculated again whenever the table grows.
    #[test]
    fn the_forecast_starts_where_the_observed_table_ends() {
        let (last_year, last_value) = TABLE[TABLE.len() - 1];
        let (earlier_year, earlier_value) = TABLE[TABLE.len() - 13];
        let (from, to, [a0, a1, a2, a3]) = FUTURE_SPLINE[0];
        assert_eq!((from, a0), (last_year, last_value));
        assert_eq!(to - from, FORECAST_YEARS);
        // The rate of the last year of observations, over the length of the segment
        let rate = (last_value - earlier_value) / (last_year - earlier_year);
        assert!((a1 - rate * (to - from)).abs() < 1e-6, "{a1} {}", rate * (to - from));
        // The long-term parabola's 32 seconds a century squared
        assert_eq!((a2 * (100.0 / (to - from)).powi(2), a3), (32.0, 0.0));
    }
}
