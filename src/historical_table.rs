// The spline fitted to the historical record of eclipses and occultations, from
// "Addendum 2020 to 'Measurement of the Earth's rotation: 720 BC to AD 2015'", L. V. Morrison,
// F. R. Stephenson, C. Y. Hohenkerk and M. Zawilski, Proc. R. Soc. A 477: 20200776 (2021),
// https://doi.org/10.1098/rspa.2020.0776: Table S15 (version 2020) as published by HM Nautical
// Almanac Office, rows 1 to 9. The later rows cover years the observed table has.
//
// Each row: the years a segment runs between, and the coefficients a0..a3 of
// ΔT = a0 + a1 t + a2 t² + a3 t³ seconds, t = (year − from) / (to − from).

pub(crate) const HISTORICAL_SPLINE: [(f64, f64, [f64; 4]); 9] = [
    (-720.0, -100.0, [20371.848, -9999.586, 776.247, 409.160]),
    (-100.0, 400.0, [11557.668, -5822.270, 1303.151, -503.433]),
    (400.0, 1000.0, [6535.116, -5671.519, -298.291, 1085.087]),
    (1000.0, 1150.0, [1650.393, -753.210, 184.811, -25.346]),
    (1150.0, 1300.0, [1056.647, -459.628, 108.771, -24.641]),
    (1300.0, 1500.0, [681.149, -421.345, 61.953, -29.414]),
    (1500.0, 1600.0, [292.343, -192.841, -6.572, 16.197]),
    (1600.0, 1650.0, [109.127, -78.697, 10.505, 3.018]),
    (1650.0, 1720.0, [43.952, -68.089, 38.333, -2.127]),
];
