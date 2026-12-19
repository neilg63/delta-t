//! Julian Day in Terrestrial Time.

use julian_day_converter::JdUt;

use crate::{DeltaT, ObservedDeltaT};

/// J2000.0 epoch (2000-01-01T12:00 TT) as a Julian Day.
pub const J2000: f64 = 2_451_545.0;

/// Seconds in a day of Terrestrial Time.
pub const SECONDS_PER_DAY: f64 = 86_400.0;

/// Julian Day in Terrestrial Time: the uniform scale of the ephemerides, ahead of Universal
/// Time by ΔT. ΔT is looked up, so a `JdTt` comes from a [`JdUt`] by [`JdTt::from_ut`];
/// [`JdTt::new`] is for a time already in Terrestrial Time, as an ephemeris service gives it.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(transparent))]
pub struct JdTt(pub f64);

impl JdTt {
    /// A Julian Day that is already in Terrestrial Time.
    #[inline]
    pub const fn new(jd: f64) -> Self {
        Self(jd)
    }

    #[inline]
    pub const fn value(self) -> f64 {
        self.0
    }

    /// Terrestrial Time for a moment in Universal Time, by the observed record of ΔT.
    pub fn from_ut(jd: JdUt) -> Self {
        Self::from_ut_with(jd, ObservedDeltaT)
    }

    /// Terrestrial Time for a moment in Universal Time, by a ΔT model of the caller's choice.
    pub fn from_ut_with(jd: JdUt, model: impl DeltaT) -> Self {
        Self(jd.0 + model.seconds(jd) / SECONDS_PER_DAY)
    }

    /// The same moment in Universal Time, by the observed record of ΔT.
    pub fn to_ut(self) -> JdUt {
        self.to_ut_with(ObservedDeltaT)
    }

    /// The same moment in Universal Time by a ΔT model. ΔT is given against Universal Time,
    /// the unknown here, so it is found in three rounds, which settle far below a millisecond.
    pub fn to_ut_with(self, model: impl DeltaT) -> JdUt {
        let mut ut = JdUt(self.0);
        for _ in 0..3 {
            ut = JdUt(self.0 - model.seconds(ut) / SECONDS_PER_DAY);
        }
        ut
    }

    /// The same moment in Universal Time by the observed record of ΔT, or an error if it is
    /// outside the range the record is supported over: see [`JdTt::try_to_ut_with`].
    pub fn try_to_ut(self) -> Result<JdUt, OutsideDeltaTRange> {
        self.try_to_ut_with(ObservedDeltaT)
    }

    /// The same moment in Universal Time by a ΔT model, or an error if it falls outside the
    /// model's range. Far from any observation ΔT is a guess of hours or days, and a
    /// Universal Time made with it would look exact and not be.
    pub fn try_to_ut_with(self, model: impl DeltaT) -> Result<JdUt, OutsideDeltaTRange> {
        let ut = self.to_ut_with(&model);
        match model.range() {
            Some((start, end)) if !(ut.0 >= start.0 && ut.0 <= end.0) => Err(OutsideDeltaTRange { jd: self, start, end }),
            _ => Ok(ut),
        }
    }

    /// How many days this moment's Terrestrial Time reading is ahead of a Universal Time one:
    /// ΔT in days when the two are the same moment.
    #[inline]
    pub fn days_ahead_of(self, jd: JdUt) -> f64 {
        self.0 - jd.0
    }

    /// Adds a (possibly fractional or negative) number of days.
    #[inline]
    pub fn add_days(self, days: f64) -> Self {
        Self(self.0 + days)
    }

    /// Days elapsed from `earlier` to `self`.
    #[inline]
    pub fn days_since(self, earlier: JdTt) -> f64 {
        self.0 - earlier.0
    }

    /// Julian centuries of 36 525 days since J2000.0, the argument of most precession and
    /// nutation series.
    #[inline]
    pub fn centuries_since_j2000(self) -> f64 {
        (self.0 - J2000) / 36_525.0
    }

    /// Seconds since J2000.0, the time argument of the JPL ephemeris files to within the two
    /// milliseconds by which their own scale (TDB) departs from Terrestrial Time.
    #[inline]
    pub fn seconds_since_j2000(self) -> f64 {
        (self.0 - J2000) * SECONDS_PER_DAY
    }
}

/// A moment in Terrestrial Time outside the range a ΔT model is supported over, so that it
/// cannot be given in Universal Time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OutsideDeltaTRange {
    /// The moment asked about.
    pub jd: JdTt,
    /// The supported range, in Universal Time.
    pub start: JdUt,
    pub end: JdUt,
}

impl std::error::Error for OutsideDeltaTRange {}

impl std::fmt::Display for OutsideDeltaTRange {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(
            f,
            "Terrestrial Time {} is outside the range Delta T is supported over (Julian Days {} to {})",
            self.jd.0, self.start.0, self.end.0
        )
    }
}

impl std::fmt::Display for JdTt {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
