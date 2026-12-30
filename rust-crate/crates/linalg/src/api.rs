use crate::matrix::algebra::eigen::ExactEigenvalues;
use crate::matrix::numerical::{EigenDecomposition, QrDecomposition};
use crate::{LinalgError, Matrix};

use algebraic::complex::SymbolicComplex;
use algebraic::expr::SymbolicExpr;
use algebraic::prelude::Rational;
use common::prelude::GrathCrateApi;
mod expression;
mod rational;
mod text;
pub use rational::{RationalMatrixApi, RationalMatrixDtoApi, RationalMatrixValue, RationalValue};
use text::{format_matrix, format_vector, parse_matrix, parse_vector};

/// Compatibility crate-level API for the current string-boundary Web UI.
///
/// New WASM-facing APIs should prefer typed marker APIs such as
/// [`RationalMatrixApi`] so the inspector can generate type-aware wrappers and
/// tests. Keep this facade available while existing screens and generated SDK
/// callers still depend on string inputs/outputs.
pub struct LinalgApi;
impl GrathCrateApi for LinalgApi {
    const CRATE_NAME: &'static str = "linalg";
}

impl LinalgApi {
    pub fn evaluate_expression(
        expression: String,
        definitions: String,
    ) -> std::result::Result<String, String> {
        expression::evaluate_expression(expression, definitions)
    }

    pub fn add_numeric(a: String, b: String) -> std::result::Result<String, LinalgError> {
        let a = parse_matrix::<f64>(&a)?;
        let b = parse_matrix::<f64>(&b)?;
        let c = a.checked_add(&b)?;
        Ok(format_matrix(&c))
    }

    pub fn add_rational(a: String, b: String) -> std::result::Result<String, LinalgError> {
        let a = parse_matrix::<Rational>(&a)?;
        let b = parse_matrix::<Rational>(&b)?;
        let c = a.checked_add(&b)?;
        Ok(format_matrix(&c))
    }

    pub fn add_symbolic(a: String, b: String) -> std::result::Result<String, LinalgError> {
        let a = parse_matrix::<SymbolicExpr>(&a)?;
        let b = parse_matrix::<SymbolicExpr>(&b)?;
        let c = a.checked_add(&b)?;
        Ok(format_matrix(&c))
    }

    pub fn mul_numeric(a: String, b: String) -> std::result::Result<String, LinalgError> {
        let a = parse_matrix::<f64>(&a)?;
        let b = parse_matrix::<f64>(&b)?;
        let c = a.checked_mul(&b)?;
        Ok(format_matrix(&c))
    }

    pub fn mul_rational(a: String, b: String) -> std::result::Result<String, LinalgError> {
        let a = parse_matrix::<Rational>(&a)?;
        let b = parse_matrix::<Rational>(&b)?;
        let c = a.checked_mul(&b)?;
        Ok(format_matrix(&c))
    }

    pub fn mul_symbolic(a: String, b: String) -> std::result::Result<String, LinalgError> {
        let a = parse_matrix::<SymbolicExpr>(&a)?;
        let b = parse_matrix::<SymbolicExpr>(&b)?;
        let c = a.checked_mul(&b)?;
        Ok(format_matrix(&c))
    }

    pub fn inv_numeric(a: String) -> std::result::Result<String, LinalgError> {
        let a = parse_matrix::<f64>(&a)?;
        let inv = a.inverse().ok_or(LinalgError::SingularMatrix)?;
        Ok(format_matrix(&inv))
    }

    pub fn inverse_exact_rational(a: String) -> std::result::Result<String, LinalgError> {
        let a = parse_matrix::<Rational>(&a)?;
        let inv = a.inverse_exact()?.ok_or(LinalgError::SingularMatrix)?;
        Ok(format_matrix(&inv))
    }

    pub fn inverse_exact_symbolic(a: String) -> std::result::Result<String, LinalgError> {
        let a = parse_matrix::<SymbolicExpr>(&a)?;
        let inv = a.inverse_exact()?.ok_or(LinalgError::SingularMatrix)?;
        Ok(format_matrix(&inv))
    }

    // UI-friendly aliases
    pub fn inv_rational(a: String) -> std::result::Result<String, LinalgError> {
        Self::inverse_exact_rational(a)
    }

    pub fn inv_symbolic(a: String) -> std::result::Result<String, LinalgError> {
        Self::inverse_exact_symbolic(a)
    }

    pub fn lu_numeric(a: String) -> std::result::Result<String, LinalgError> {
        let a = parse_matrix::<f64>(&a)?;
        let lu = a.lu_decompose_basic()?;
        Ok(format!("{}|{}", format_matrix(&lu.l), format_matrix(&lu.u)))
    }

    pub fn lu_exact_rational(a: String) -> std::result::Result<String, LinalgError> {
        let a = parse_matrix::<Rational>(&a)?;
        let lu = a.lu_exact()?;
        Ok(format!("{}|{}", format_matrix(&lu.l), format_matrix(&lu.u)))
    }

    pub fn lu_exact_symbolic(a: String) -> std::result::Result<String, LinalgError> {
        let a = parse_matrix::<SymbolicExpr>(&a)?;
        let lu = a.lu_exact()?;
        Ok(format!("{}|{}", format_matrix(&lu.l), format_matrix(&lu.u)))
    }

    // UI-friendly aliases
    pub fn lu_rational(a: String) -> std::result::Result<String, LinalgError> {
        Self::lu_exact_rational(a)
    }

    pub fn lu_symbolic(a: String) -> std::result::Result<String, LinalgError> {
        Self::lu_exact_symbolic(a)
    }

    pub fn qr_numeric(a: String) -> std::result::Result<String, LinalgError> {
        let a = parse_matrix::<f64>(&a)?;
        let qr = a.qr_decomposition()?;
        Ok(format!("{}|{}", format_matrix(&qr.q), format_matrix(&qr.r)))
    }

    pub fn qr_rational(_a: String) -> std::result::Result<String, LinalgError> {
        Err(LinalgError::NotImplemented)
    }

    pub fn qr_symbolic(a: String) -> std::result::Result<String, LinalgError> {
        let a = parse_matrix::<SymbolicExpr>(&a)?;
        let qr = a.qr_exact()?;
        Ok(format!("{}|{}", format_matrix(&qr.q), format_matrix(&qr.r)))
    }

    pub fn svd_numeric(a: String) -> std::result::Result<String, LinalgError> {
        let a = parse_matrix::<f64>(&a)?;
        let (u, s, v) = crate::decomposition::svd_factors(&a)?;
        Ok(format!(
            "{}|{}|{}",
            format_matrix(&u),
            format_matrix(&s),
            format_matrix(&v)
        ))
    }

    pub fn svd_rational(_a: String) -> std::result::Result<String, LinalgError> {
        Err(LinalgError::NotImplemented)
    }

    pub fn svd_symbolic(a: String) -> std::result::Result<String, LinalgError> {
        let a = parse_matrix::<SymbolicExpr>(&a)?;
        let a_c = a.map(|x| SymbolicComplex::from_real(x.clone()));
        let svd = a_c.svd_exact()?;
        Ok(format!(
            "{}|{}|{}",
            format_matrix(&svd.u),
            format_matrix(&svd.s),
            format_matrix(&svd.v)
        ))
    }

    pub fn eigenvalues_numeric(a: String) -> std::result::Result<String, LinalgError> {
        let a = parse_matrix::<f64>(&a)?;
        let eig = a.eigen_decomposition()?;
        let vals = eig
            .eigen_values
            .into_iter()
            .map(|v| v.to_string())
            .collect::<Vec<_>>()
            .join(",");
        let vecs = format_matrix(&eig.eigen_vectors);
        Ok(format!("{}|{}", vals, vecs))
    }

    pub fn eigenvalues_rational(a: String) -> std::result::Result<String, LinalgError> {
        let a = parse_matrix::<Rational>(&a)?;
        let values = a.eigenvalues_exact()?;
        Ok(values
            .into_iter()
            .map(|v| v.to_string())
            .collect::<Vec<_>>()
            .join(","))
    }

    pub fn eigenvalues_symbolic(_a: String) -> std::result::Result<String, LinalgError> {
        Err(LinalgError::NotImplemented)
    }

    pub fn mul_vector_numeric(
        a_csv: String,
        v_csv: String,
    ) -> std::result::Result<String, LinalgError> {
        let a = parse_matrix::<f64>(&a_csv)?;
        let v = parse_vector::<f64>(&v_csv)?;
        let out = a.checked_mul_vector(&v)?;
        Ok(format_vector(&out))
    }

    pub fn mul_vector_rational(
        a_csv: String,
        v_csv: String,
    ) -> std::result::Result<String, LinalgError> {
        let a = parse_matrix::<Rational>(&a_csv)?;
        let v = parse_vector::<Rational>(&v_csv)?;
        let out = a.checked_mul_vector(&v)?;
        Ok(format_vector(&out))
    }

    pub fn mul_vector_symbolic(
        a_csv: String,
        v_csv: String,
    ) -> std::result::Result<String, LinalgError> {
        let a = parse_matrix::<SymbolicExpr>(&a_csv)?;
        let v = parse_vector::<SymbolicExpr>(&v_csv)?;
        let out = a.checked_mul_vector(&v)?;
        Ok(format_vector(&out))
    }

    pub fn solve_vector_numeric(
        a_csv: String,
        b_csv: String,
    ) -> std::result::Result<String, LinalgError> {
        let a = parse_matrix::<f64>(&a_csv)?;
        let b = parse_vector::<f64>(&b_csv)?;
        let x = a.solve_generic(&b)?;
        Ok(format_vector(&x))
    }

    pub fn solve_vector_rational(
        a_csv: String,
        b_csv: String,
    ) -> std::result::Result<String, LinalgError> {
        let a = parse_matrix::<Rational>(&a_csv)?;
        let b = parse_vector::<Rational>(&b_csv)?;
        let x = a.solve_generic(&b)?;
        Ok(format_vector(&x))
    }

    pub fn solve_vector_symbolic(
        a_csv: String,
        b_csv: String,
    ) -> std::result::Result<String, LinalgError> {
        let a = parse_matrix::<SymbolicExpr>(&a_csv)?;
        let b = parse_vector::<SymbolicExpr>(&b_csv)?;
        let x = a.solve_generic(&b)?;
        Ok(format_vector(&x))
    }

    pub fn mul_symbolic_complex(a: String, b: String) -> std::result::Result<String, LinalgError> {
        let a = parse_matrix::<SymbolicComplex>(&a)?;
        let b = parse_matrix::<SymbolicComplex>(&b)?;
        let c = a.checked_mul(&b)?;
        Ok(format_matrix(&c))
    }

    pub fn conj_transpose_symbolic(a: String) -> std::result::Result<String, LinalgError> {
        let a = parse_matrix::<SymbolicComplex>(&a)?;
        Ok(format_matrix(&a.conjugate_transpose()))
    }
}
