use crate::continuous::TransferFunction as CTF;
use crate::discrete::TransferFunction as DTF;
use crate::Polynomial;
use crate::RationalFunction as CRational;
use num_complex::Complex;

fn poly_pow(mut base: Polynomial<f64>, mut exp: usize) -> Polynomial<f64> {
    let mut result = Polynomial::one();
    while exp > 0 {
        if exp & 1 == 1 {
            result = &result * &base;
        }
        if exp > 1 {
            base = &base * &base;
        }
        exp >>= 1;
    }
    result
}

// 双一次変換（一般化）: s = K * (1 - z^{-1})/(1 + z^{-1})（内部用）
fn bilinear_transform_with_k_polys(
    analog_b: &Polynomial<f64>,
    analog_a: &Polynomial<f64>,
    k: f64,
) -> (Polynomial<f64>, Polynomial<f64>) {
    use std::cmp::max;
    assert!(k.is_finite() && k > 0.0, "k must be positive");
    let n = max((analog_b.deg() + 1) as usize, (analog_a.deg() + 1) as usize);

    let x = Polynomial::new(vec![0.0, 1.0]); // x = z^{-1}
    let one = Polynomial::one();
    let base_plus = &one + &x; // (1 + x)
    let base_minus = &one - &x; // (1 - x)

    let mut bz = vec![Polynomial::zero(); n];
    let mut az = vec![Polynomial::zero(); n];

    let mut power_k = 1.0; // K^i
    for i in 0..n {
        let p = poly_pow(base_plus.clone(), n - 1 - i);
        let m = poly_pow(base_minus.clone(), i);
        let coeffs = &p * &m; // (1+x)^{n-1-i} (1-x)^i

        let b_i = analog_b.get(i);
        if b_i != 0.0 {
            bz[i] = &coeffs * (b_i * power_k);
        }
        let a_i = analog_a.get(i);
        if a_i != 0.0 {
            az[i] = &coeffs * (a_i * power_k);
        }
        power_k *= k;
    }

    let num = bz.iter().fold(Polynomial::zero(), |acc, p| &acc + p);
    let den = az.iter().fold(Polynomial::zero(), |acc, p| &acc + p);
    (num, den)
}

// 逆Tustin（離散→連続）。z^{-1} = (1 - s/K)/(1 + s/K)（内部用）
fn inverse_tustin_polys(
    discrete_b: &Polynomial<f64>,
    discrete_a: &Polynomial<f64>,
    k: f64,
) -> (Polynomial<f64>, Polynomial<f64>) {
    use std::cmp::max;
    assert!(k.is_finite() && k > 0.0);
    let n = max(
        (discrete_b.deg() + 1) as usize,
        (discrete_a.deg() + 1) as usize,
    );

    let s = Polynomial::new(vec![0.0, 1.0]); // s
    let one = Polynomial::one();
    let t = &s / k; // s/K
    let plus = &one + &t; // (1 + s/K)
    let minus = &one - &t; // (1 - s/K)

    let mut bn = vec![Polynomial::zero(); n];
    let mut an = vec![Polynomial::zero(); n];
    for i in 0..n {
        let p = poly_pow(plus.clone(), n - 1 - i);
        let m = poly_pow(minus.clone(), i);
        let basis = &p * &m; // (1 + s/K)^{n-1-i} (1 - s/K)^i
        let b_i = discrete_b.get(i);
        if b_i != 0.0 {
            bn[i] = &basis * b_i;
        }
        let a_i = discrete_a.get(i);
        if a_i != 0.0 {
            an[i] = &basis * a_i;
        }
    }
    let num = bn.iter().fold(Polynomial::zero(), |acc, p| &acc + p);
    let den = an.iter().fold(Polynomial::zero(), |acc, p| &acc + p);
    (num, den)
}

// === Public TF-based API ===

/// 双一次（一般化・K指定）: s = K * (1 - z^{-1})/(1 + z^{-1})
/// 返す離散TFには fs を保持させます（fs はメタ情報としてセット）。
pub fn bilinear_transform_with_k(ctf: &CTF, k: f64, fs: f64) -> DTF {
    assert!(k.is_finite() && k > 0.0);
    assert!(fs > 0.0);
    let (b, a) = bilinear_transform_with_k_polys(&ctf.ratio.numerator, &ctf.ratio.denominator, k);
    DTF::new_with_fs(b, a, fs)
}

/// 双一次（Tustin）: 連続TF → 離散TF（fsを保持）
pub fn bilinear_transform(ctf: &CTF, fs: f64) -> DTF {
    // ユーザー提案に合わせ、K=2fs の一般化Tustinを用いる
    bilinear_transform_with_k(ctf, 2.0 * fs, fs)
}

/// プリワープ付き双一次: 連続TF → 離散TF
pub fn bilinear_transform_prewarp(ctf: &CTF, fs: f64, f_warp_hz: f64) -> DTF {
    use std::f64::consts::PI;
    assert!(fs > 0.0 && f_warp_hz >= 0.0);
    let k = if f_warp_hz == 0.0 {
        2.0 * fs
    } else {
        let omega_a = 2.0 * PI * f_warp_hz; // rad/s
        let omega_d = 2.0 * PI * f_warp_hz / fs; // rad/sample
        omega_a / (omega_d / 2.0).tan()
    };
    bilinear_transform_with_k(ctf, k, fs)
}

/// 逆Tustin: 離散TF → 連続TF（k を与える）
pub fn inverse_tustin(dtf: &DTF, k: f64) -> CTF {
    let (b, a) = inverse_tustin_polys(&dtf.ratio.numerator, &dtf.ratio.denominator, k);
    CTF::new(b, a)
}

/// 逆Tustin（Hz 指定プリワープ定数）
pub fn inverse_tustin_prewarp(dtf: &DTF, fs: f64, f_warp_hz: f64) -> CTF {
    use std::f64::consts::PI;
    assert!(fs > 0.0 && f_warp_hz >= 0.0);
    let k = if f_warp_hz == 0.0 {
        2.0 * fs
    } else {
        let omega_a = 2.0 * PI * f_warp_hz; // rad/s
        let omega_d = 2.0 * PI * f_warp_hz / fs; // rad/sample
        omega_a / (omega_d / 2.0).tan()
    };
    inverse_tustin(dtf, k)
}

mod impulse;
pub use impulse::*;
