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
        e.define(&definitions, transfer)?;
        e.functions.insert(
            "feedback".into(),
            Box::new(|args| match args {
                [g, h] => Ok(g.feedback(h, 1)),
                _ => Err("Expected feedback(G,H)".into()),
            }),
        );
        let tf = e.evaluate(&expression)?;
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
}
