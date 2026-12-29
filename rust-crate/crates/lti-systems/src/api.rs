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
    e.evaluate(expression)
}
