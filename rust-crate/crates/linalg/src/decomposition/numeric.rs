use super::{matrix_from_rows, rows};
use crate::matrix::numerical::{EigenDecomposition, QrDecomposition, SvdDeComposition};
use crate::{LinalgError, Matrix};
use common::prelude::{GrathDto, GrathTypeApi};

#[derive(Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct NumericMatrixValue {
    pub values: Vec<Vec<f64>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct NumericLu {
    pub lower: Vec<Vec<f64>>,
    pub upper: Vec<Vec<f64>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct NumericQr {
    pub q: Vec<Vec<f64>>,
    pub r: Vec<Vec<f64>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct NumericSvd {
    pub u: Vec<Vec<f64>>,
    pub s: Vec<Vec<f64>>,
    pub v: Vec<Vec<f64>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct NumericEigen {
    pub values: Vec<f64>,
    pub vectors: Vec<Vec<f64>>,
}

impl GrathDto for NumericMatrixValue {}
impl GrathDto for NumericLu {}
impl GrathDto for NumericQr {}
impl GrathDto for NumericSvd {}
impl GrathDto for NumericEigen {}

pub struct NumericMatrixApi;
impl GrathTypeApi for NumericMatrixApi {
    type Target = NumericMatrixValue;
    const TS_NAME: &'static str = "NumericMatrix";
}

impl NumericMatrixValue {
    fn into_matrix(self) -> crate::Result<Matrix<f64>> {
        matrix_from_rows(self.values, |n| {
            if n.is_finite() {
                Ok(n)
            } else {
                Err("expected a finite number".into())
            }
        })
    }
}

fn numeric_rows(m: &Matrix<f64>) -> Vec<Vec<f64>> {
    rows(m, |x| *x)
}

// A = U S V^T。旧文字列 API も同じ形の長方形の S を返す。
pub(crate) fn svd_factors(
    a: &Matrix<f64>,
) -> crate::Result<(Matrix<f64>, Matrix<f64>, Matrix<f64>)> {
    let svd = a.svd()?;
    let mut s = Matrix::zeros(a.rows, a.cols);
    for i in 0..a.rows.min(a.cols).min(svd.sigma.dim()) {
        s[(i, i)] = svd.sigma[i];
    }
    Ok((svd.u, s, svd.v))
}

impl NumericMatrixApi {
    pub fn lu(value: NumericMatrixValue) -> std::result::Result<NumericLu, LinalgError> {
        let lu = value.into_matrix()?.lu_decompose_basic()?;
        Ok(NumericLu {
            lower: numeric_rows(&lu.l),
            upper: numeric_rows(&lu.u),
        })
    }
    pub fn qr(value: NumericMatrixValue) -> std::result::Result<NumericQr, LinalgError> {
        let qr = value.into_matrix()?.qr_decomposition()?;
        Ok(NumericQr {
            q: numeric_rows(&qr.q),
            r: numeric_rows(&qr.r),
        })
    }
    pub fn svd(value: NumericMatrixValue) -> std::result::Result<NumericSvd, LinalgError> {
        let (u, s, v) = svd_factors(&value.into_matrix()?)?;
        Ok(NumericSvd {
            u: numeric_rows(&u),
            s: numeric_rows(&s),
            v: numeric_rows(&v),
        })
    }
    pub fn eigen(value: NumericMatrixValue) -> std::result::Result<NumericEigen, LinalgError> {
        let eigen = value.into_matrix()?.eigen_decomposition()?;
        Ok(NumericEigen {
            values: eigen.eigen_values,
            vectors: numeric_rows(&eigen.eigen_vectors),
        })
    }
}
