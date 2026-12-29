//! 連続時間の負帰還系。x = ω² の多項式から交差点を求める。
use crate::ContinuousTransferFunction;
use num_complex::Complex;
use serde_json::json;

// B(jω) conj(A(jω)) の実部、または虚部を ω で割った多項式。
fn product(b: &[f64], a: &[f64], imaginary: bool) -> Vec<f64> {
    let mut out = vec![0.; (a.len() + b.len()) / 2];
    for (i, u) in b.iter().enumerate() {
        for (j, v) in a.iter().enumerate() {
            if (i + j) % 2 != imaginary as usize {
                continue;
            }
            let sign = if ((i + j) / 2 + j) % 2 == 0 { 1. } else { -1. };
            out[(i + j) / 2] += sign * u * v;
        }
    }
    out
}

// x > 1 では x^degree で割り、次数が高いときのオーバーフローを避ける。
fn relative_value(c: &[f64], x: f64) -> f64 {
    let (mut y, mut scale) = (0., 0.);
    for i in 0..c.len() {
        let (k, t) = if x > 1. {
            (i, 1. / x)
        } else {
            (c.len() - 1 - i, x)
        };
        y = y * t + c[k];
        scale = scale * t + c[k].abs();
    }
    if scale == 0. {
        0.
    } else {
        y / scale
    }
}

// 導関数の根で単調区間に分け、符号が変わらない接点も検出する。
fn roots(c: &[f64], lo: f64, hi: f64) -> Vec<f64> {
    let Some(degree) = c.iter().rposition(|v| *v != 0.) else {
        return vec![];
    };
    if degree == 0 {
        return vec![];
    }
    let c = &c[..=degree];
    let derivative: Vec<_> = c
        .iter()
        .enumerate()
        .skip(1)
        .map(|(i, v)| *v * i as f64 / degree as f64)
        .collect();
    let mut boundaries = vec![lo];
    boundaries.extend(
        roots(&derivative, lo, hi)
            .into_iter()
            .filter(|x| *x > lo && *x < hi),
    );
    boundaries.push(hi);
    let mut found = Vec::new();
    for (i, &x) in boundaries.iter().enumerate() {
        let y = relative_value(c, x);
        if y.abs() < 1e-12 {
            found.push(x);
            continue;
        }
        if i == 0 {
            continue;
        }
        let mut left = boundaries[i - 1];
        let mut right = x;
        let yl = relative_value(c, left);
        if yl.abs() < 1e-12 || yl.signum() == y.signum() {
            continue;
        }
        for _ in 0..70 {
            let mid = left.sqrt() * right.sqrt();
            if mid <= left || mid >= right {
                break;
            }
            let v = relative_value(c, mid);
            if v == 0. {
                left = mid;
                break;
            }
            if v.signum() == yl.signum() {
                left = mid;
            } else {
                right = mid;
            }
        }
        found.push(left);
    }
    found
}

pub(crate) fn analyze(
    tf: &ContinuousTransferFunction,
    feedback: bool,
    low: f64,
    high: f64,
) -> Result<String, String> {
    let (lo, hi) = (low * low, high * high);
    if !(low > 0. && lo > 0. && hi.is_finite() && high > low) {
        return Err("角周波数は 0 < 下限 < 上限 となるように入力してください。".into());
    }
    let (b, a) = (tf.b_coeffs(), tf.a_coeffs());
    if b.len().max(a.len()) > 33 {
        return Err("安定余裕の計算は32次まで対応しています。".into());
    }
    let mut gain = product(b, b, false);
    gain.resize(b.len().max(a.len()), 0.);
    for (v, d) in gain.iter_mut().zip(product(a, a, false)) {
        *v -= d;
    }
    let phase = product(b, a, true);
    if gain.iter().chain(&phase).any(|x| !x.is_finite()) {
        return Err("係数の大きさを調整してください。".into());
    }
    let mut gain_crossings = Vec::new();
    let mut phase_crossings = Vec::new();
    for x in roots(&gain, lo, hi) {
        let w = x.sqrt();
        let v = tf.eval_s(Complex::new(0., w));
        if (v.norm() - 1.).abs() < 1e-7 {
            // −180° に最も近い枝に対する符号付き位相余裕。
            let pm = if v.im == 0. && v.re > 0. {
                180.
            } else {
                (-v).arg().to_degrees()
            };
            gain_crossings.push([w, if pm.abs() < 1e-10 { 0. } else { pm }]);
        }
    }
    for x in roots(&phase, lo, hi) {
        let w = x.sqrt();
        let v = tf.eval_s(Complex::new(0., w));
        if v.re < 0. && v.norm().is_finite() && v.im.abs() < 1e-7 * v.norm() {
            let gm = -20. * v.norm().log10();
            phase_crossings.push([w, if gm.abs() < 1e-10 { 0. } else { gm }]);
        }
    }
    Ok(json!({
        "feedback":feedback,"numerator":b,"denominator":a,
        "gain_crossings":gain_crossings,"phase_crossings":phase_crossings,
        "unity":gain.iter().all(|x|*x==0.),"real_axis":phase.iter().all(|x|*x==0.)
    })
    .to_string())
}
