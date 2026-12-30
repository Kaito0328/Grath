use super::{matrix_from_rows, rows};
use crate::matrix::algebra::eigen::ExactEigenvalues;
use crate::{LinalgError, Matrix, Rational, Scalar};
use algebraic::{complex::SymbolicComplex, expr::SymbolicExpr};
use common::prelude::{GrathDto, GrathTypeApi};

// 各セルを独立した式として受け取り、分数や根号を丸めずに返す。
#[derive(Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ExactMatrixValue {
    pub values: Vec<Vec<String>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ExactLu {
    pub lower: Vec<Vec<String>>,
    pub upper: Vec<Vec<String>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ExactQr {
    pub q: Vec<Vec<String>>,
    pub r: Vec<Vec<String>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ExactSvd {
    pub u: Vec<Vec<String>>,
    pub s: Vec<Vec<String>>,
    pub v: Vec<Vec<String>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ExactEigen {
    pub values: Vec<String>,
}

impl GrathDto for ExactMatrixValue {}
impl GrathDto for ExactLu {}
impl GrathDto for ExactQr {}
impl GrathDto for ExactSvd {}
impl GrathDto for ExactEigen {}

pub struct ExactMatrixApi;
impl GrathTypeApi for ExactMatrixApi {
    type Target = ExactMatrixValue;
    const TS_NAME: &'static str = "ExactMatrix";
}
impl ExactMatrixValue {
    fn parse<T: Scalar + std::str::FromStr>(self) -> crate::Result<Matrix<T>>
    where
        T::Err: std::fmt::Display,
    {
        matrix_from_rows(self.values, |v| {
            v.trim().parse::<T>().map_err(|e| e.to_string())
        })
    }
}
fn text_rows<T: std::fmt::Display>(m: &Matrix<T>) -> Vec<Vec<String>> {
    rows(m, ToString::to_string)
}
impl ExactMatrixApi {
    pub fn lu_rational(value: ExactMatrixValue) -> std::result::Result<ExactLu, LinalgError> {
        let lu = value.parse::<Rational>()?.lu_exact()?;
        Ok(ExactLu {
            lower: text_rows(&lu.l),
            upper: text_rows(&lu.u),
        })
    }
    pub fn lu_symbolic(value: ExactMatrixValue) -> std::result::Result<ExactLu, LinalgError> {
        let lu = value.parse::<SymbolicExpr>()?.lu_exact()?;
        Ok(ExactLu {
            lower: text_rows(&lu.l),
            upper: text_rows(&lu.u),
        })
    }
    pub fn qr_symbolic(value: ExactMatrixValue) -> std::result::Result<ExactQr, LinalgError> {
        let qr = value.parse::<SymbolicExpr>()?.qr_exact()?;
        Ok(ExactQr {
            q: text_rows(&qr.q),
            r: text_rows(&qr.r),
        })
    }
    pub fn svd_symbolic(value: ExactMatrixValue) -> std::result::Result<ExactSvd, LinalgError> {
        let a = value
            .parse::<SymbolicExpr>()?
            .map(|x| SymbolicComplex::from_real(x.clone()));
        let svd = a.svd_exact()?;
        Ok(ExactSvd {
            u: text_rows(&svd.u),
            s: text_rows(&svd.s),
            v: text_rows(&svd.v),
        })
    }
    pub fn eigenvalues_rational(
        value: ExactMatrixValue,
    ) -> std::result::Result<ExactEigen, LinalgError> {
        let values = value.parse::<Rational>()?.eigenvalues_exact()?;
        Ok(ExactEigen {
            values: values.iter().map(ToString::to_string).collect(),
        })
    }
}
