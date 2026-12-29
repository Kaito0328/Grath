use crate::ContinuousTransferFunction as Tf;
use algebraic::expr::{coefficients, Evaluator};
use common::prelude::GrathCrateApi;
pub struct LtiSystemsApi;
impl GrathCrateApi for LtiSystemsApi {
    const CRATE_NAME: &'static str = "lti-systems";
}
fn transfer(s: &str) -> Result<Tf, String> {
    let (b, a) = s.split_once('|').unwrap_or((s, "1"));
    let a = coefficients(a)?;
    if a.iter().all(|x| *x == 0.) {
        return Err("Zero denominator".into());
    }
    Ok(Tf::from_coeffs(coefficients(b)?, a))
}
impl LtiSystemsApi {
    /// 連続系を ZOH と双一次変換で離散化。period は秒、omega は rad/s。
    pub fn discrete_response(
        expression: String,
        definitions: String,
        period: f64,
        omega: Vec<f64>,
        count: usize,
    ) -> Result<String, String> {
        crate::sampling::compare(&evaluate(&expression, &definitions)?, period, &omega, count)
    }

    /// 最外層の負帰還を開いてループ伝達関数を求める。その他は入力式を開ループとする。
    pub fn stability_margins(
        expression: String,
        definitions: String,
        low: f64,
        high: f64,
    ) -> Result<String, String> {
        use algebraic::expr::{parse_expression, Expression};
        let ast = parse_expression(&expression)?;
        let evaluator = make_evaluator(&definitions)?;
        let (system, feedback) = match &ast {
            Expression::Apply(name, args) if name == "feedback" && args.len() == 2 => {
                let g = evaluator.evaluate_ast(&args[0])?;
                let h = evaluator.evaluate_ast(&args[1])?;
                (g.series(&h), true)
            }
            _ => (evaluator.evaluate_ast(&ast)?, false),
        };
        crate::margins::analyze(&system, feedback, low, high)
    }

    /// Direct impulse weight D, then (unit step, regular impulse) at t = k*duration/(count-1).
    pub fn time_response(
        expression: String,
        definitions: String,
        duration: f64,
        count: usize,
    ) -> Result<Vec<f64>, String> {
        if !duration.is_finite() || duration <= 0. || !(2..=4096).contains(&count) {
            return Err("Invalid duration or sample count".into());
        }
        let tf = evaluate(&expression, &definitions)?;
        let num = &tf.ratio.numerator;
        let den = &tf.ratio.denominator;
        if num.deg() > den.deg() {
            return Err("時間応答は分子の次数が分母の次数以下のときに表示できます。".into());
        }
        let mut data = Vec::with_capacity(1 + 2 * count);
        if den.deg() == 0 {
            let gain = tf.b_coeffs().first().copied().unwrap_or(0.) / tf.a_coeffs()[0];
            data.push(gain);
            for _ in 0..count {
                data.extend([gain, 0.]);
            }
        } else {
            if den.deg() > 32 {
                return Err("時間応答は32次まで対応しています。".into());
            }
            let ss = crate::ContinuousStateSpace::from_tf_siso(num, den);
            let dt = duration / (count - 1) as f64;
            if !dt.recip().is_finite()
                || ss
                    .a
                    .data
                    .iter()
                    .chain(&ss.b.data)
                    .any(|v| !(v * dt).is_finite() || (v * dt).abs() > 1e12)
            {
                return Err("時間範囲か係数を調整してください。".into());
            }
            let sampled = ss.c2d_zoh(dt.recip());
            data.push(ss.d[(0, 0)]);
            // A unit impulse jumps the continuous state to B at t=0+.
            // The subsequent free response is C exp(At) B, independent of the sampling interval.
            let mut x = ss.b;
            for step in crate::responses::step_response_discrete_ss(&sampled, count) {
                data.extend([step, (&ss.c * &x)[(0, 0)]]);
                x = &sampled.a * &x;
            }
        }
        if data.iter().any(|v| !v.is_finite()) {
            return Err("時間応答が発散しました。表示時間を短くしてください。".into());
        }
        Ok(data)
    }

    /// Pole count followed by (real, imaginary) pairs, poles first and then finite zeros.
    pub fn pole_zero_map(expression: String, definitions: String) -> Result<Vec<f64>, String> {
        let tf = evaluate(&expression, &definitions)?;
        let n = tf.ratio.denominator.deg().max(0) as usize;
        let m = tf.ratio.numerator.deg().max(0) as usize;
        if n.max(m) > 32 {
            return Err("極零点の表示は32次まで対応しています。".into());
        }
        let mut data = vec![n as f64];
        for (degree, poly) in [(n, &tf.ratio.denominator), (m, &tf.ratio.numerator)] {
            if degree == 0 {
                continue;
            }
            let roots = poly.find_roots();
            if roots.len() != degree {
                return Err("根をすべて計算できませんでした。".into());
            }
            for root in roots {
                if !root.re.is_finite() || !root.im.is_finite() {
                    return Err("根の計算が収束しませんでした。".into());
                }
                data.extend([root.re + 0., root.im + 0.]);
            }
        }
        Ok(data)
    }

    pub fn evaluate_transfer_expression(
        expression: String,
        definitions: String,
    ) -> Result<String, String> {
        let tf = evaluate(&expression, &definitions)?;
        let csv = |v: &[f64]| {
            v.iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(",")
        };
        Ok(format!(
            "numerator={};denominator={}",
            csv(tf.b_coeffs()),
            csv(tf.a_coeffs())
        ))
    }

    /// Interleaved real and imaginary parts of G(jω) for angular frequencies in rad/s.
    pub fn frequency_response(
        expression: String,
        definitions: String,
        omega: Vec<f64>,
    ) -> Result<Vec<f64>, String> {
        if omega.is_empty() || omega.len() > 4096 || omega.iter().any(|w| !w.is_finite() || *w < 0.)
        {
            return Err("Expected 1 to 4096 non-negative angular frequencies".into());
        }
        let tf = evaluate(&expression, &definitions)?;
        let mut response = Vec::with_capacity(omega.len() * 2);
        for w in omega {
            let value = tf.eval_s(num_complex::Complex::new(0., w));
            if !value.re.is_finite() || !value.im.is_finite() {
                return Err(format!("Undefined response at ω = {w} rad/s"));
            }
            response.extend([value.re, value.im]);
        }
        Ok(response)
    }
}

fn evaluate(expression: &str, definitions: &str) -> Result<Tf, String> {
    make_evaluator(definitions)?.evaluate(expression)
}

fn make_evaluator(definitions: &str) -> Result<Evaluator<'static, Tf>, String> {
    let mut e = Evaluator {
        literal: transfer,
        variables: Default::default(),
        functions: Default::default(),
        binary: |op, a, b| match op {
            '+' => Ok(a.parallel(&b)),
            '-' => Ok(a.parallel(&transfer("-1")?.series(&b))),
            '*' => Ok(a.series(&b)),
            '/' if b.b_coeffs().iter().any(|x| *x != 0.) => Ok(a.series(&Tf::from_coeffs(
                b.a_coeffs().to_vec(),
                b.b_coeffs().to_vec(),
            ))),
            _ => Err("Invalid transfer operation".into()),
        },
    };
    e.define(definitions, transfer)?;
    e.functions.insert(
        "feedback".into(),
        Box::new(|args| match args {
            [g, h] => {
                let loop_gain = g.series(h);
                if (&loop_gain.ratio.numerator + &loop_gain.ratio.denominator).is_zero() {
                    return Err("Feedback denominator is zero".into());
                }
                Ok(g.feedback(h, 1))
            }
            _ => Err("Expected feedback(G,H)".into()),
        }),
    );
    Ok(e)
}
