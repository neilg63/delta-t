//! ΔT, the difference between Terrestrial Time and Universal Time, and a Julian Day type for
//! Terrestrial Time.
//!
//! Universal Time follows the rotation of the Earth, which is irregular and slowing.
//! Terrestrial Time is uniform, and is the scale of planetary ephemerides and of the
//! precession and nutation series. ΔT = TT − UT is measured, not computed: about 69 seconds
//! now, half an hour in the year 1000, hours in antiquity.
//!
//! ```
//! use delta_t::{DeltaT, JdTt, JdUt, ObservedDeltaT};
//!
//! // 2000-01-01T12:00 UT
//! let ut = JdUt(2_451_545.0);
//! let tt = JdTt::from_ut(ut);
//! assert!((tt.days_ahead_of(ut) * 86_400.0 - 63.83).abs() < 0.01);
//! assert!((ObservedDeltaT.seconds(ut) - 63.83).abs() < 0.01);
//! // and back, to well within a millisecond
//! assert!((tt.to_ut().0 - ut.0).abs() < 1e-8);
//! ```
//!
//! A model is supported over a range of dates: [`ObservedDeltaT::range`]. A moment given in
//! Terrestrial Time outside it has no Universal Time worth the name, and
//! [`JdTt::try_to_ut`] says so.
//!
//! [`ObservedDeltaT`] is the model used unless another is named. Any other source of ΔT is a
//! type with the [`DeltaT`] trait, taken by [`JdTt::from_ut_with`] and [`JdTt::to_ut_with`].

#[cfg(feature = "historical")]
mod historical_table;
mod future_table;
mod jd_tt;
mod observed;
// Values such as 6.28 are data, not constants of mathematics.
#[allow(clippy::approx_constant)]
mod observed_table;

pub use jd_tt::{JdTt, OutsideDeltaTRange, J2000, SECONDS_PER_DAY};
pub use julian_day_converter::JdUt;
pub use observed::{DeltaTBasis, ObservedDeltaT, FORECAST_YEARS};

/// A source of ΔT: how many seconds Terrestrial Time is ahead of Universal Time at a moment.
pub trait DeltaT {
    /// ΔT = TT − UT in seconds at a moment in Universal Time.
    fn seconds(&self, jd: JdUt) -> f64;

    /// The moments in Universal Time between which the model is supported, if it has
    /// limits. [`JdTt::try_to_ut_with`] gives no answer outside them.
    fn range(&self) -> Option<(JdUt, JdUt)> {
        None
    }
}

/// A reference to a model is a model, so one can be passed on without being given up.
impl<M: DeltaT + ?Sized> DeltaT for &M {
    fn seconds(&self, jd: JdUt) -> f64 {
        (**self).seconds(jd)
    }

    fn range(&self) -> Option<(JdUt, JdUt)> {
        (**self).range()
    }
}

/// Compiles the README's examples as tests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;
