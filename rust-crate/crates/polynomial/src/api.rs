use algebraic::expr::SymbolicExpr;
use common::prelude::GrathCrateApi;

use crate::core::Polynomial;

pub struct PolynomialApi;

impl GrathCrateApi for PolynomialApi {
    const CRATE_NAME: &'static str = "polynomial";
}

impl PolynomialApi {
    /// Coefficients in ascending order. Preserve multiplicity and exact root formatting.
    pub fn solve_rational(coeffs: String) -> std::result::Result<String, String> {
        let values = coeffs
            .split(',')
            .map(|s| s.trim().parse::<algebraic::rational::Rational>())
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        let roots = crate::solver::PolynomialSolver::solve_rational(values);
        let output: Vec<_> = roots
            .iter()
            .map(|root| serde_json::json!({"text": root.to_string(), "latex": root.to_latex()}))
            .collect();
        serde_json::to_string(&output).map_err(|e| e.to_string())
    }

    pub fn evaluate_expression(
        expression: String,
        definitions: String,
    ) -> std::result::Result<String, String> {
        type P = Polynomial<f64>;
        fn parse(s: &str) -> Result<P, String> {
            Ok(P::new(algebraic::expr::coefficients(s)?))
        }
        let mut e = algebraic::expr::Evaluator {
            literal: parse,
            variables: Default::default(),
            functions: Default::default(),
            binary: |op, a, b| match op {
                '+' => Ok(&a + &b),
                '-' => Ok(&a - &b),
                '*' => Ok(&a * &b),
                '^' if b.deg() <= 0
                    && b.get(0).fract() == 0.
                    && (0.0..=100.).contains(&b.get(0))
                    && a.deg() * b.get(0) as isize <= 4096 =>
                {
                    Ok((0..b.get(0) as usize).fold(P::one(), |v, _| &v * &a))
                }
                _ => Err("Invalid polynomial operation".into()),
            },
        };
        e.define(&definitions, parse)?;
        e.functions.insert(
            "diff".into(),
            Box::new(|args| match args {
                [x] => Ok(x.differentiate()),
                _ => Err("Expected diff(P)".into()),
            }),
        );
        let result = e.evaluate(&expression)?;
        Ok(if result.is_zero() {
            "0".into()
        } else {
            result
                .coeffs
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(",")
        })
    }

    pub fn find_roots_symbolic_expr(
        coeffs: String,
    ) -> std::result::Result<String, algebraic::error::AlgebraicError> {
        let coeffs = parse_symbolic_coeffs(&coeffs)?;
        let poly = Polynomial::new(coeffs);
        let roots = poly.find_roots_symbolic_expr();
        Ok(roots
            .into_iter()
            .map(|r| r.to_string())
            .collect::<Vec<_>>()
            .join(","))
    }
}

fn parse_symbolic_coeffs(
    text: &str,
) -> std::result::Result<Vec<SymbolicExpr>, algebraic::error::AlgebraicError> {
    let raw = text.trim();
    let raw = raw.trim_start_matches('[').trim_end_matches(']');
    let raw = raw.trim();

    if raw.is_empty() {
        return Ok(Vec::new());
    }

    raw.split(',')
        .map(|s| s.trim().parse::<SymbolicExpr>())
        .collect()
}
