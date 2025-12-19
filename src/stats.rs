/// Basic statistical helpers (no heavy dependencies).

/// Mean of a slice.
pub fn mean(xs: &[f64]) -> f64 {
    if xs.is_empty() { return f64::NAN; }
    xs.iter().sum::<f64>() / xs.len() as f64
}

/// Sample variance with Bessel correction (ddof=1).
pub fn var_sample(xs: &[f64]) -> f64 {
    if xs.len() < 2 { return f64::NAN; }
    let m = mean(xs);
    let mut s = 0.0;
    for &x in xs { s += (x - m) * (x - m); }
    s / (xs.len() as f64 - 1.0)
}

/// Standard error of the mean.
pub fn se_mean(xs: &[f64]) -> f64 {
    if xs.len() < 2 { return f64::NAN; }
    (var_sample(xs) / xs.len() as f64).sqrt()
}
