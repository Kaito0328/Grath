use super::*;

/// FIRローパス係数のPolynomial版。係数は低次→高次で h[0], h[1], ... を x^0, x^1, ... に対応付ける。
pub fn design_fir_lowpass_poly(
    num_taps: usize,
    normalized_cutoff: f64,
    window_type: WindowType,
) -> Polynomial<f64> {
    assert!(num_taps > 0, "Number of taps must be positive.");
    assert!(
        normalized_cutoff > 0.0 && normalized_cutoff < 0.5,
        "Normalized cutoff must be between 0.0 and 0.5."
    );
    assert!(
        num_taps % 2 != 0,
        "Number of taps should be odd for a Type I filter."
    );

    let mut ideal_response = Vec::with_capacity(num_taps);
    let center = (num_taps - 1) as f64 / 2.0;
    for i in 0..num_taps {
        let t = i as f64 - center;
        if t == 0.0 {
            ideal_response.push(2.0 * normalized_cutoff);
        } else {
            let pi_t = PI * t;
            ideal_response.push((2.0 * normalized_cutoff * pi_t).sin() / pi_t);
        }
    }
    let window = generate_window(num_taps, window_type);
    let coeffs: Vec<f64> = ideal_response
        .into_iter()
        .zip(window.iter().cloned())
        .map(|(h, w)| h * w)
        .collect();
    Polynomial::new(coeffs)
}

/// FIRハイパス係数のPolynomial版
pub fn design_fir_highpass_poly(
    num_taps: usize,
    normalized_cutoff: f64,
    window_type: WindowType,
) -> Polynomial<f64> {
    assert!(num_taps > 0, "Number of taps must be positive.");
    assert!(
        normalized_cutoff > 0.0 && normalized_cutoff < 0.5,
        "Normalized cutoff must be between 0.0 and 0.5."
    );
    assert!(
        num_taps % 2 != 0,
        "Number of taps should be odd for a Type I filter."
    );

    let mut ideal_response = Vec::with_capacity(num_taps);
    let center = (num_taps - 1) as f64 / 2.0;
    for i in 0..num_taps {
        let t = i as f64 - center;
        if t == 0.0 {
            ideal_response.push(1.0 - 2.0 * normalized_cutoff);
        } else {
            let pi_t = PI * t;
            ideal_response.push(-((2.0 * normalized_cutoff * pi_t).sin() / pi_t));
        }
    }
    let window = generate_window(num_taps, window_type);
    let coeffs: Vec<f64> = ideal_response
        .into_iter()
        .zip(window.iter().cloned())
        .map(|(h, w)| h * w)
        .collect();
    Polynomial::new(coeffs)
}

/// FIRバンドパス係数のPolynomial版
pub fn design_fir_bandpass_poly(
    num_taps: usize,
    normalized_f1: f64,
    normalized_f2: f64,
    window_type: WindowType,
) -> Polynomial<f64> {
    assert!(num_taps > 0, "Number of taps must be positive.");
    assert!(
        normalized_f1 > 0.0 && normalized_f1 < 0.5,
        "normalized_f1 must be between 0.0 and 0.5."
    );
    assert!(
        normalized_f2 > 0.0 && normalized_f2 < 0.5,
        "normalized_f2 must be between 0.0 and 0.5."
    );
    assert!(
        normalized_f1 < normalized_f2,
        "require f1 < f2 for bandpass"
    );
    assert!(
        num_taps % 2 != 0,
        "Number of taps should be odd for a Type I filter."
    );

    let mut ideal_response = Vec::with_capacity(num_taps);
    let center = (num_taps - 1) as f64 / 2.0;
    for i in 0..num_taps {
        let t = i as f64 - center;
        if t == 0.0 {
            ideal_response.push(2.0 * (normalized_f2 - normalized_f1));
        } else {
            let pi_t = PI * t;
            let num = (2.0 * normalized_f2 * pi_t).sin() - (2.0 * normalized_f1 * pi_t).sin();
            ideal_response.push(num / pi_t);
        }
    }
    let window = generate_window(num_taps, window_type);
    let coeffs: Vec<f64> = ideal_response
        .into_iter()
        .zip(window.iter().cloned())
        .map(|(h, w)| h * w)
        .collect();
    Polynomial::new(coeffs)
}

/// FIRバンドストップ係数のPolynomial版
pub fn design_fir_bandstop_poly(
    num_taps: usize,
    normalized_f1: f64,
    normalized_f2: f64,
    window_type: WindowType,
) -> Polynomial<f64> {
    assert!(num_taps > 0, "Number of taps must be positive.");
    assert!(
        normalized_f1 > 0.0 && normalized_f1 < 0.5,
        "normalized_f1 must be between 0.0 and 0.5."
    );
    assert!(
        normalized_f2 > 0.0 && normalized_f2 < 0.5,
        "normalized_f2 must be between 0.0 and 0.5."
    );
    assert!(
        normalized_f1 < normalized_f2,
        "require f1 < f2 for bandstop"
    );
    assert!(
        num_taps % 2 != 0,
        "Number of taps should be odd for a Type I filter."
    );

    let mut ideal_response = Vec::with_capacity(num_taps);
    let center = (num_taps - 1) as f64 / 2.0;
    for i in 0..num_taps {
        let t = i as f64 - center;
        if t == 0.0 {
            ideal_response.push(1.0 - 2.0 * (normalized_f2 - normalized_f1));
        } else {
            let pi_t = PI * t;
            let num = (2.0 * normalized_f1 * pi_t).sin() - (2.0 * normalized_f2 * pi_t).sin();
            ideal_response.push(num / pi_t);
        }
    }
    let window = generate_window(num_taps, window_type);
    let coeffs: Vec<f64> = ideal_response
        .into_iter()
        .zip(window.iter().cloned())
        .map(|(h, w)| h * w)
        .collect();
    Polynomial::new(coeffs)
}
