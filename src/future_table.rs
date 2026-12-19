// The forecast of ΔT for the century after the observed table, pre-calculated in the form of
// the historical spline: a parabola from the last observed value (2026.75: 69.2065 s), at the
// mean rate of the last year of observations (0.1156 s a year), with the acceleration of the
// long-term parabola of Morrison & Stephenson (2004): 32 s a century squared.
//
// Each row: the years a segment runs between, and the coefficients a0..a3 of
// ΔT = a0 + a1 t + a2 t² + a3 t³ seconds, t = (year − from) / (to − from).
//
// Recalculate it whenever the observed table is extended: a test holds the two together.

pub(crate) const FUTURE_SPLINE: [(f64, f64, [f64; 4]); 1] = [
    (2026.75, 2126.75, [69.2065, 11.56, 32.0, 0.0]),
];
