use super::*;

pub fn design_analog_butterworth(
    order: usize,
    spec: AnalogFilterSpec,
) -> ContinuousTransferFunction {
    // 正規化LP(ZPK) → 変換(ZPK) → 最後に1回だけTF化
    let zpk_lp = design_analog_butterworth_lp(order, 1.0);
    let zpk_out = lp_zpk_to(&zpk_lp, spec);
    ContinuousTransferFunction::from_zpk(&zpk_out)
}

pub fn design_analog_chebyshev1(
    order: usize,
    ripple_db: f64,
    spec: AnalogFilterSpec,
) -> ContinuousTransferFunction {
    let zpk_lp = design_analog_chebyshev1_lp(order, ripple_db, 1.0);
    let zpk_out = lp_zpk_to(&zpk_lp, spec);
    ContinuousTransferFunction::from_zpk(&zpk_out)
}

pub fn design_analog_chebyshev2(
    order: usize,
    stopband_atten_db: f64,
    spec: AnalogFilterSpec,
) -> ContinuousTransferFunction {
    let zpk_lp = design_analog_chebyshev2_lp(order, stopband_atten_db, 1.0);
    let zpk_out = lp_zpk_to(&zpk_lp, spec);
    ContinuousTransferFunction::from_zpk(&zpk_out)
}

// ===== ZPK プロトタイプ（LP）作成 =====

/// Butterworth LP (ZPK)
pub fn design_analog_butterworth_lp(order: usize, cutoff_freq: f64) -> zpk::ContinuousZpk {
    assert!(cutoff_freq > 0.0);
    assert!(order >= 1);
    let mut poles: Vec<Complex<f64>> = Vec::with_capacity(order);
    for k in 0..order {
        let theta = PI * (2 * (k as i32) + 1) as f64 / (2.0 * order as f64);
        poles.push(Complex::new(
            -cutoff_freq * theta.sin(),
            cutoff_freq * theta.cos(),
        ));
    }
    let mut prod = Complex::new(1.0, 0.0);
    for p in &poles {
        prod *= -p;
    }
    let gain = prod.re;
    zpk::ContinuousZpk::new(Vec::new(), poles, gain)
}

/// Chebyshev Type I LP (ZPK)
pub fn design_analog_chebyshev1_lp(
    order: usize,
    ripple_db: f64,
    cutoff_freq: f64,
) -> zpk::ContinuousZpk {
    assert!(order >= 1);
    assert!(cutoff_freq > 0.0);
    assert!(ripple_db >= 0.0);
    let epsilon = (10.0_f64.powf(ripple_db / 10.0) - 1.0).sqrt();
    let u = (1.0 / epsilon).asinh() / (order as f64);
    let mut poles: Vec<Complex<f64>> = Vec::with_capacity(order);
    for m in 1..=order {
        let theta = PI * (2 * m - 1) as f64 / (2.0 * order as f64);
        poles.push(Complex::new(
            -cutoff_freq * u.sinh() * theta.sin(),
            cutoff_freq * u.cosh() * theta.cos(),
        ));
    }
    let mut prod = Complex::new(1.0, 0.0);
    for p in &poles {
        prod *= -p;
    }
    let gain = prod.re;
    zpk::ContinuousZpk::new(Vec::new(), poles, gain)
}

/// Chebyshev Type II (Inverse) LP (ZPK)
pub fn design_analog_chebyshev2_lp(
    order: usize,
    stopband_atten_db: f64,
    cutoff_freq: f64,
) -> zpk::ContinuousZpk {
    assert!(order >= 1);
    assert!(cutoff_freq > 0.0);
    assert!(stopband_atten_db > 0.0);
    let eps = 1.0 / (10.0_f64.powf(stopband_atten_db / 10.0) - 1.0).sqrt();
    let u = (1.0 / eps).asinh() / (order as f64);

    let mut zeros: Vec<Complex<f64>> = Vec::with_capacity(order);
    for m in 1..=order / 2 {
        let theta = PI * (2 * m - 1) as f64 / (2.0 * order as f64);
        let w = cutoff_freq / theta.cos();
        zeros.push(Complex::new(0.0, w));
        zeros.push(Complex::new(0.0, -w));
    }

    let mut poles: Vec<Complex<f64>> = Vec::with_capacity(order);
    for m in 1..=order {
        let theta = PI * (2 * m - 1) as f64 / (2.0 * order as f64);
        let a = u.sinh() * theta.sin();
        let b = u.cosh() * theta.cos();
        let q = Complex::new(-a, b);
        let sp = cutoff_freq * q.conj() / (q.norm_sqr());
        poles.push(sp);
    }

    let mut num_prod = Complex::new(1.0, 0.0);
    for z in &zeros {
        num_prod *= -z;
    }
    let mut den_prod = Complex::new(1.0, 0.0);
    for p in &poles {
        den_prod *= -p;
    }
    let k = if num_prod == Complex::new(0.0, 0.0) {
        1.0
    } else {
        (den_prod / num_prod).re
    };
    zpk::ContinuousZpk::new(zeros, poles, k)
}
