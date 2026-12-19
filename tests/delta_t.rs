use delta_t::{DeltaT, DeltaTBasis, JdTt, JdUt, ObservedDeltaT, J2000};

/// The Julian Day at the start of 1 January of a year.
fn new_year(year: i32) -> JdUt {
    let y = (year - 1) as f64;
    JdUt(1_721_425.5 + 365.0 * y + (y / 4.0).floor() - (y / 100.0).floor() + (y / 400.0).floor())
}

#[test]
fn observed_values() {
    let seconds = |year| ObservedDeltaT.seconds(new_year(year));
    assert_eq!(new_year(2000), JdUt(2_451_544.5));
    assert!((seconds(2000) - 63.83).abs() < 0.05);
    assert!((seconds(2020) - 69.36).abs() < 0.05);
    assert!((seconds(2026) - 69.1).abs() < 0.2);
    assert!((seconds(1900) + 2.7).abs() < 0.5);
    // as tabulated: other reconstructions of this era differ by several seconds
    assert!((seconds(1700) - 21.0).abs() < 0.5);
}

#[cfg(feature = "historical")]
#[test]
fn historical_values() {
    let seconds = |year: f64| ObservedDeltaT::seconds_at(1_721_057.5 + year * 365.25);
    // The published spline at the start of some of its segments
    for (year, published) in [(-720.0, 20371.848), (-100.0, 11557.668), (400.0, 6535.116), (1000.0, 1650.393), (1500.0, 292.343)] {
        assert!((seconds(year) - published).abs() < 0.5, "{year}: {}", seconds(year));
    }
    // and within a segment
    assert!((seconds(0.0) - 10441.3).abs() < 1.0, "{}", seconds(0.0));
    // It falls all the way to the observed table, which it meets without a step
    let mut before = seconds(-720.0);
    for year in (-710..=1650).step_by(10) {
        let now = seconds(year as f64);
        assert!(now < before && before - now < 200.0, "{year}");
        before = now;
    }
    assert!((seconds(1656.99) - seconds(1657.01)).abs() < 0.1);
    // nor is there one where it begins
    assert!((seconds(-720.01) - seconds(-719.99)).abs() < 1.0);
    assert!(seconds(-1000.0) > seconds(-720.0));
}

#[test]
fn no_step_where_the_sources_meet() {
    let (first, last) = ObservedDeltaT::table_span();
    for year in [first, last, last + delta_t::FORECAST_YEARS, -500.0, 500.0, 1600.0] {
        let jd = 2_451_544.5 + (year - 2000.0) * 365.2425;
        let step = ObservedDeltaT::seconds_at(jd + 1.0) - ObservedDeltaT::seconds_at(jd - 1.0);
        assert!(step.abs() < 0.5, "{year}: {step}");
    }
}

#[test]
fn basis_of_a_value() {
    assert_eq!(ObservedDeltaT::basis(new_year(1900)), DeltaTBasis::Observed);
    assert_eq!(ObservedDeltaT::basis(new_year(2020)), DeltaTBasis::Observed);
    assert_eq!(ObservedDeltaT::basis(new_year(2100)), DeltaTBasis::Forecast);
    assert_eq!(ObservedDeltaT::basis(new_year(2200)), DeltaTBasis::Extrapolated);
    assert_eq!(ObservedDeltaT::basis(new_year(-3000)), DeltaTBasis::Extrapolated);
    assert_eq!((DeltaTBasis::Forecast.key(), DeltaTBasis::Extrapolated.key()), ("forecast", "extrapolated"));
    let end = ObservedDeltaT::table_end();
    assert_eq!(ObservedDeltaT::basis(end.add_days(-1.0)), DeltaTBasis::Observed);
    assert_eq!(ObservedDeltaT::basis(end.add_days(1.0)), DeltaTBasis::Forecast);
    // Before the table: historical with the feature, out of range without it
    let early = if cfg!(feature = "historical") { DeltaTBasis::Historical } else { DeltaTBasis::Extrapolated };
    assert_eq!(ObservedDeltaT::basis(new_year(1000)), early);
    assert_eq!(ObservedDeltaT::basis(new_year(-700)), early);
    assert_eq!(ObservedDeltaT::basis(new_year(-721)), DeltaTBasis::Extrapolated);
}

#[test]
fn the_supported_range() {
    let (first_year, last_year) = ObservedDeltaT::year_range();
    let (_, table_end) = ObservedDeltaT::table_span();
    assert_eq!(last_year, table_end + 100.0);
    assert_eq!(first_year, if cfg!(feature = "historical") { -720.0 } else { 1657.0 });
    let (start, end) = ObservedDeltaT::range();
    assert!(ObservedDeltaT::covers(start) && ObservedDeltaT::covers(end) && ObservedDeltaT::covers(new_year(2000)));
    assert!(!ObservedDeltaT::covers(start.add_days(-1.0)) && !ObservedDeltaT::covers(end.add_days(1.0)));
    assert_eq!(ObservedDeltaT.range(), Some((start, end)));
}

#[test]
fn the_forecast() {
    let seconds = |year: f64| ObservedDeltaT::seconds_at(2_451_544.5 + (year - 2000.0) * 365.2425);
    let (_, last) = ObservedDeltaT::table_span();
    // It leaves the last observed value at the rate of the last year: a tenth of a second or so
    assert!((seconds(last + 1.0) - seconds(last)).abs() < 0.2);
    // rises ever faster, and never falls
    let mut before = seconds(last);
    let mut step_before = 0.0;
    for ahead in 1..=100 {
        let now = seconds(last + ahead as f64);
        assert!(now > before && now - before > step_before - 1e-9, "{ahead}");
        (step_before, before) = (now - before, now);
    }
    // by the acceleration of the long-term parabola: 32 seconds in a century, on top of
    // what the present rate adds
    let rate = seconds(last + 1e-6) - seconds(last);
    assert!((seconds(last + 100.0) - seconds(last) - 32.0 - rate * 1e8).abs() < 0.5);
    assert!((70.0..75.0).contains(&seconds(2050.0)), "{}", seconds(2050.0));
    assert!((85.0..125.0).contains(&seconds(last + 100.0)), "{}", seconds(last + 100.0));
}

#[test]
fn terrestrial_time_outside_the_range() {
    let (start, end) = ObservedDeltaT::range();
    // Within it, the checked conversion is the plain one
    let tt = JdTt::from_ut(new_year(2000));
    assert_eq!(tt.try_to_ut(), Ok(tt.to_ut()));
    assert!(JdTt::from_ut(end.add_days(-1.0)).try_to_ut().is_ok());
    assert!(JdTt::from_ut(start.add_days(1.0)).try_to_ut().is_ok());
    // Outside it there is no answer, though the unchecked conversion still extrapolates
    for ut in [start.add_days(-400.0), end.add_days(400.0), new_year(-5000), new_year(5000)] {
        let tt = JdTt::from_ut(ut);
        let refused = tt.try_to_ut().unwrap_err();
        assert_eq!((refused.jd, refused.start, refused.end), (tt, start, end));
        assert!(refused.to_string().contains("outside the range"));
        assert!((tt.to_ut().0 - ut.0).abs() * 86_400.0 < 1e-3);
    }
    // A model with no limits refuses nothing
    struct Fixed;
    impl DeltaT for Fixed {
        fn seconds(&self, _: JdUt) -> f64 {
            60.0
        }
    }
    assert!(JdTt(0.0).try_to_ut_with(Fixed).is_ok());
}

#[test]
fn terrestrial_time_and_back() {
    let ut = new_year(2020);
    let tt = JdTt::from_ut(ut);
    assert!((tt.days_ahead_of(ut) * 86_400.0 - ObservedDeltaT.seconds(ut)).abs() < 1e-4);
    for year in [-1000, 1, 1000, 1657, 1700, 1900, 1972, 2020, 2027, 2126, 2127, 2200] {
        let ut = new_year(year).add_days(123.456);
        let back = JdTt::from_ut(ut).to_ut();
        assert!((back.0 - ut.0).abs() * 86_400.0 < 1e-3, "{year}");
    }
}

#[test]
fn a_model_of_the_callers_own() {
    /// A fixed ΔT, as for a test or a what-if.
    struct Fixed(f64);
    impl DeltaT for Fixed {
        fn seconds(&self, _: JdUt) -> f64 {
            self.0
        }
    }
    let ut = JdUt(J2000);
    let tt = JdTt::from_ut_with(ut, Fixed(86_400.0));
    assert_eq!(tt, JdTt(J2000 + 1.0));
    assert_eq!(tt.to_ut_with(Fixed(86_400.0)), ut);
    // by reference, so the model can be used again
    let model = Fixed(43_200.0);
    assert_eq!(JdTt::from_ut_with(ut, &model), JdTt(J2000 + 0.5));
    assert_eq!(JdTt::from_ut_with(ut, &model).to_ut_with(&model), ut);
}

#[test]
fn units_of_terrestrial_time() {
    assert_eq!(JdTt::new(J2000).centuries_since_j2000(), 0.0);
    assert_eq!(JdTt::new(J2000 + 36_525.0).centuries_since_j2000(), 1.0);
    assert_eq!(JdTt::new(J2000 + 1.0).seconds_since_j2000(), 86_400.0);
    assert_eq!(JdTt(J2000).add_days(2.5).days_since(JdTt(J2000)), 2.5);
    assert_eq!(JdTt(2_451_545.25).to_string(), "2451545.25");
}

#[cfg(feature = "serde")]
#[test]
fn serde_as_a_bare_number() {
    assert_eq!(serde_json::to_string(&JdTt(2_451_545.25)).unwrap(), "2451545.25");
    assert_eq!(serde_json::from_str::<JdTt>("2451545.25").unwrap(), JdTt(2_451_545.25));
    assert_eq!(serde_json::to_string(&DeltaTBasis::Forecast).unwrap(), "\"forecast\"");
}
