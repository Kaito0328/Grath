use crate::{ContinuousStateSpace, ContinuousTransferFunction, DiscreteStateSpace};
use linalg::Matrix;
use num_complex::Complex;
use serde_json::{json, Value};
use std::f64::consts::PI;

fn tustin(ss: &ContinuousStateSpace, t: f64) -> Result<DiscreteStateSpace, String> {
    // s = (2/T)(z-1)/(z+1)。直接項にも半サンプル分の補正が加わる。
    let eye = Matrix::identity(ss.a.rows);
    let half = &ss.a * (t / 2.);
    let inv = (&eye - &half)
        .inverse()
        .ok_or("双一次変換が特異です。サンプリング周期を変更してください。")?;
    let a = &inv * &(&eye + &half);
    let b = (&inv * &ss.b) * t;
    let c = &ss.c * &inv;
    let d = &ss.d + &((&ss.c * &b) * 0.5);
    Ok(DiscreteStateSpace { a, b, c, d })
}

// C (zI-A)⁻¹ B + D を実部と虚部に分けて解く。高次の係数の差し引きを避ける。
fn response(ss: &DiscreteStateSpace, theta: f64) -> Option<[f64; 2]> {
    let n = ss.a.rows;
    let (sin, cos) = if theta >= PI {
        (0., -1.)
    } else {
        theta.sin_cos()
    };
    let mut m = Matrix::zeros(2 * n, 2 * n);
    let mut rhs = Matrix::zeros(2 * n, 1);
    for i in 0..n {
        for j in 0..n {
            let v = if i == j {
                cos - ss.a[(i, j)]
            } else {
                -ss.a[(i, j)]
            };
            m[(i, j)] = v;
            m[(n + i, n + j)] = v;
        }
        m[(i, i + n)] = -sin;
        m[(n + i, i)] = sin;
        rhs[(i, 0)] = ss.b[(i, 0)];
    }
    let x = m.solve_matrix(&rhs).ok()?;
    let mut re = ss.d[(0, 0)];
    let mut im = 0.;
    for i in 0..n {
        re += ss.c[(0, i)] * x[(i, 0)];
        im += ss.c[(0, i)] * x[(i + n, 0)];
    }
    (re.is_finite() && im.is_finite()).then_some([re + 0., im + 0.])
}

fn report(
    ss: &DiscreteStateSpace,
    poles: Vec<Complex<f64>>,
    t: f64,
    omega: &[f64],
    count: usize,
    nyquist_limit: Option<f64>,
) -> Result<Value, String> {
    let (num, den) = ss.siso_coefficients();
    // 正の z の多項式を z^n で割る。次数の低い分子には先頭の遅延を残す。
    let delays = |mut values: Vec<f64>| {
        values.resize(ss.a.rows + 1, 0.);
        values.reverse();
        for v in &mut values {
            *v += 0.;
        }
        values
    };
    let b = delays(num.coeffs);
    let a = delays(den.coeffs);
    if a.iter().chain(&b).any(|v| !v.is_finite()) || poles.iter().any(|p| !p.norm().is_finite()) {
        return Err("離散化で数値が発散しました。周期や係数を調整してください。".into());
    }
    let roots: Vec<_> = poles.iter().map(|p| [p.re + 0., p.im + 0.]).collect();
    let frequency: Vec<_> = omega
        .iter()
        .map(|&w| {
            // z=-1 は Tustin で s=∞ に対応する。相殺の丸め誤差を避けて連続系の直接項を使う。
            if w == PI / t {
                if let Some(d) = nyquist_limit {
                    return Some([d, 0.]);
                }
                return response(ss, PI);
            }
            response(ss, w * t)
        })
        .collect();
    let step = crate::responses::step_response_discrete_ss(ss, count);
    Ok(json!({"a":a,"b":b,"poles":roots,"frequency":frequency,"step":step}))
}

pub(crate) fn compare(
    tf: &ContinuousTransferFunction,
    t: f64,
    omega: &[f64],
    count: usize,
) -> Result<String, String> {
    if !t.is_finite() || t <= 0. || !(PI / t).is_finite() || !(2..=4096).contains(&count) {
        return Err("正のサンプリング周期と2〜4096点を指定してください。".into());
    }
    if omega.is_empty()
        || omega.len() > 1024
        || omega
            .iter()
            .any(|w| !w.is_finite() || *w < 0. || *w > PI / t)
    {
        return Err("角周波数はナイキスト角周波数以下で指定してください。".into());
    }
    let n = tf.ratio.denominator.deg();
    if tf.ratio.numerator.deg() > n || !(0..=12).contains(&n) {
        return Err(
            "離散化は分子次数が分母次数以下で、分母が12次以下の系に対応しています。".into(),
        );
    }
    if n == 0 {
        let k = tf.b_coeffs()[0] / tf.a_coeffs()[0];
        if !k.is_finite() {
            return Err("ゲインが有限値ではありません。".into());
        }
        let constant = json!({"a":[1.0],"b":[k],"poles":[],"frequency":vec![[k,0.];omega.len()],"step":vec![k;count]});
        return Ok(json!({"zoh":constant,"tustin":constant}).to_string());
    }
    let ss = ContinuousStateSpace::from_tf_siso(&tf.ratio.numerator, &tf.ratio.denominator);
    if ss
        .a
        .data
        .iter()
        .chain(&ss.b.data)
        .any(|v| !(v * t).is_finite() || (v * t).abs() > 1e12)
    {
        return Err("サンプリング周期か係数を調整してください。".into());
    }
    let poles = tf.poles();
    if poles.len() != n as usize {
        return Err("極の計算に失敗しました。".into());
    }
    let zoh = report(
        &ss.c2d_zoh(1. / t),
        poles.iter().map(|p| (*p * t).exp()).collect(),
        t,
        omega,
        count,
        None,
    )?;
    let bilinear = tustin(&ss, t)?;
    let mapped = poles
        .iter()
        .map(|p| {
            let x = *p * (t / 2.);
            (1. + x) / (1. - x)
        })
        .collect();
    let tustin = report(&bilinear, mapped, t, omega, count, Some(ss.d[(0, 0)]))?;
    Ok(json!({"zoh":zoh,"tustin":tustin}).to_string())
}
