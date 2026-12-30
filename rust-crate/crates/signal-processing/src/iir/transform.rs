use super::*;

pub(super) fn prewarp_rad_per_s(fs: f64, f_hz: f64) -> f64 {
    // ωa = 2 fs tan(π f/fs)
    assert!(fs > 0.0);
    if f_hz <= 0.0 {
        return 0.0;
    }
    let x = std::f64::consts::PI * f_hz / fs;
    2.0 * fs * x.tan()
}

fn zpk_lp_scale(zpk_lp: &zpk::ContinuousZpk, wc: f64) -> zpk::ContinuousZpk {
    let zeros: Vec<_> = zpk_lp.zeros.iter().map(|&r| r * wc).collect();
    let poles: Vec<_> = zpk_lp.poles.iter().map(|&r| r * wc).collect();
    let gain = zpk_lp.gain * wc.powi((zeros.len() as i32) - (poles.len() as i32));
    zpk::ContinuousZpk::new(zeros, poles, gain)
}

fn zpk_lp_to_hp(zpk_lp: &zpk::ContinuousZpk, wc: f64) -> zpk::ContinuousZpk {
    let z = &zpk_lp.zeros;
    let p = &zpk_lp.poles;
    let n = zpk_lp.poles.len();
    let mut zeros: Vec<Complex<f64>> = Vec::new();
    // map finite zeros
    for &zr in z {
        if zr == Complex::new(0.0, 0.0) {
            // LP 零点が原点なら HP では無限遠 → 無視（次数調整は原点零点で）
            continue;
        }
        zeros.push(wc / zr);
    }
    // add zeros at origin to match order
    while zeros.len() < n {
        zeros.push(Complex::new(0.0, 0.0));
    }
    let poles: Vec<_> = p.iter().map(|&pr| wc / pr).collect();
    // HP の高域利得を 1 に（k = 1）
    zpk::ContinuousZpk::new(zeros, poles, 1.0)
}

fn map_root_lp_to_bp(r: Complex<f64>, w0: f64, bw: f64) -> [Complex<f64>; 2] {
    // s^2 - (r*bw) s + w0^2 = 0
    let rbw = r * Complex::new(bw, 0.0);
    let disc = rbw * rbw - Complex::new(4.0 * w0 * w0, 0.0);
    let sqrt_disc = disc.sqrt();
    let s1 = (rbw + sqrt_disc) * Complex::new(0.5, 0.0);
    let s2 = (rbw - sqrt_disc) * Complex::new(0.5, 0.0);
    [s1, s2]
}

fn zpk_lp_to_bp(zpk_lp: &zpk::ContinuousZpk, w1: f64, w2: f64) -> zpk::ContinuousZpk {
    let z = &zpk_lp.zeros;
    let p = &zpk_lp.poles;
    assert!(w1 > 0.0 && w2 > 0.0 && w2 > w1);
    let w0 = (w1 * w2).sqrt();
    let bw = w2 - w1;

    let mut zeros: Vec<Complex<f64>> = Vec::new();
    for &zr in z {
        let pair = map_root_lp_to_bp(zr, w0, bw);
        zeros.push(pair[0]);
        zeros.push(pair[1]);
    }
    // all-pole LP → N 個の原点零点追加（BPでは N 個の s=0 零点と ∞ 零点が生じる）
    let n = p.len();
    for _ in 0..n {
        zeros.push(Complex::new(0.0, 0.0));
    }

    let mut poles: Vec<Complex<f64>> = Vec::with_capacity(2 * n);
    for &pr in p {
        let pair = map_root_lp_to_bp(pr, w0, bw);
        poles.push(pair[0]);
        poles.push(pair[1]);
    }

    // ゲインは |H(j w0)| = 1 に正規化
    let mut zpk_tmp = zpk::ContinuousZpk::new(zeros, poles, 1.0);
    let val = zpk_tmp.eval_s(Complex::new(0.0, w0));
    let k = 1.0 / val.norm();
    zpk_tmp.gain = k;
    zpk_tmp
}

fn map_root_lp_to_bs(r: Complex<f64>, w0: f64, bw: f64) -> [Complex<f64>; 2] {
    // r s^2 - bw s + r w0^2 = 0 → s = [bw ± sqrt(bw^2 - 4 r^2 w0^2)] / (2 r)
    let r2 = r * r;
    let disc = Complex::new(bw * bw, 0.0) - Complex::new(4.0 * w0 * w0, 0.0) * r2;
    let sqrt_disc = disc.sqrt();
    let num1 = Complex::new(bw, 0.0) + sqrt_disc;
    let num2 = Complex::new(bw, 0.0) - sqrt_disc;
    let denom = Complex::new(2.0, 0.0) * r;
    [num1 / denom, num2 / denom]
}

fn zpk_lp_to_bs(zpk_lp: &zpk::ContinuousZpk, w1: f64, w2: f64) -> zpk::ContinuousZpk {
    let z = &zpk_lp.zeros;
    let p = &zpk_lp.poles;
    let _k = zpk_lp.gain;
    assert!(w1 > 0.0 && w2 > 0.0 && w2 > w1);
    let w0 = (w1 * w2).sqrt();
    let bw = w2 - w1;

    let mut zeros: Vec<Complex<f64>> = Vec::new();
    for &zr in z {
        let pair = map_root_lp_to_bs(zr, w0, bw);
        zeros.push(pair[0]);
        zeros.push(pair[1]);
    }
    // all-pole LP → 零点を ±j w0 に N 個ずつ追加
    let n = p.len();
    for _ in 0..n {
        zeros.push(Complex::new(0.0, w0));
        zeros.push(Complex::new(0.0, -w0));
    }

    let mut poles: Vec<Complex<f64>> = Vec::with_capacity(2 * n);
    for &pr in p {
        let pair = map_root_lp_to_bs(pr, w0, bw);
        poles.push(pair[0]);
        poles.push(pair[1]);
    }

    // ゲイン: H(0)=1 に正規化
    let zpk_tmp = zpk::ContinuousZpk::new(zeros, poles, 1.0);
    let mut num_prod = Complex::new(1.0, 0.0);
    for z in &zpk_tmp.zeros {
        num_prod *= -z;
    }
    let mut den_prod = Complex::new(1.0, 0.0);
    for p in &zpk_tmp.poles {
        den_prod *= -p;
    }
    let k = if num_prod == Complex::new(0.0, 0.0) {
        1.0
    } else {
        (den_prod / num_prod).re
    };
    zpk::ContinuousZpk::new(zpk_tmp.zeros, zpk_tmp.poles, k)
}

/// ZPKのLPプロトタイプから指定特性へ（ZPKのまま）
pub fn lp_zpk_to(zpk_lp: &zpk::ContinuousZpk, spec: AnalogFilterSpec) -> zpk::ContinuousZpk {
    match spec {
        AnalogFilterSpec::Lowpass { wc } => zpk_lp_scale(zpk_lp, wc),
        AnalogFilterSpec::Highpass { wc } => zpk_lp_to_hp(zpk_lp, wc),
        AnalogFilterSpec::Bandpass { w1, w2 } => zpk_lp_to_bp(zpk_lp, w1, w2),
        AnalogFilterSpec::Bandstop { w1, w2 } => zpk_lp_to_bs(zpk_lp, w1, w2),
    }
}

// ===== 統一 API: Butterworth / Chebyshev I / Chebyshev II =====
