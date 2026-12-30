use crate::{LinalgError, Matrix, Rational};
use common::prelude::{GrathDto, GrathTypeApi};
pub struct RationalMatrixApi;
pub struct RationalMatrixDtoApi;

/// Stable, structured representation of a rational number at the SDK
/// boundary.  It deliberately does not expose `Rational`'s implementation
/// details such as its lazy-normalization flag.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct RationalValue {
    pub numer: i64,
    pub denom: u64,
}

/// A matrix DTO keeps its row shape for forms, tables, and charts.  The Rust
/// matrix continues to use its compact flat storage internally.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct RationalMatrixValue {
    pub values: Vec<Vec<RationalValue>>,
}

impl GrathDto for RationalValue {}
impl GrathDto for RationalMatrixValue {}

impl GrathTypeApi for RationalMatrixApi {
    type Target = Matrix<Rational>;
    const TS_NAME: &'static str = "RationalMatrix";
}

impl GrathTypeApi for RationalMatrixDtoApi {
    type Target = RationalMatrixValue;
    const TS_NAME: &'static str = "RationalMatrixDto";
}

impl RationalValue {
    fn into_rational(self) -> std::result::Result<Rational, LinalgError> {
        let denom = i64::try_from(self.denom).map_err(|_| LinalgError::InvalidArgument {
            text: "rational denominator exceeds the supported i64 range".to_string(),
        })?;
        Rational::try_new(self.numer, denom).map_err(|error| LinalgError::InvalidArgument {
            text: format!("invalid rational DTO: {error}"),
        })
    }

    fn from_rational(value: Rational) -> Self {
        Self {
            numer: value.numer(),
            denom: value.denom(),
        }
    }
}

impl RationalMatrixValue {
    fn into_matrix(self) -> std::result::Result<Matrix<Rational>, LinalgError> {
        let rows = self.values.len();
        let cols = self.values.first().map_or(0, Vec::len);
        if self.values.iter().any(|row| row.len() != cols) {
            return Err(LinalgError::InvalidArgument {
                text: "matrix DTO rows must all have the same length".to_string(),
            });
        }
        let data = self
            .values
            .into_iter()
            .flatten()
            .map(RationalValue::into_rational)
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Matrix::new(rows, cols, data)
    }

    fn from_matrix(value: Matrix<Rational>) -> Self {
        let values = (0..value.rows)
            .map(|row| {
                (0..value.cols)
                    .map(|col| RationalValue::from_rational(value[(row, col)].clone()))
                    .collect()
            })
            .collect();
        Self { values }
    }
}

/// DTO-first matrix API for new UI.  The existing `RationalMatrixApi` and
/// `LinalgApi::*_rational(String)` functions remain compatible text APIs.
impl RationalMatrixDtoApi {
    pub fn zeros(rows: usize, cols: usize) -> RationalMatrixValue {
        RationalMatrixValue::from_matrix(Matrix::zeros(rows, cols))
    }

    pub fn rows(value: RationalMatrixValue) -> usize {
        value.values.len()
    }

    pub fn inverse(
        value: RationalMatrixValue,
    ) -> std::result::Result<RationalMatrixValue, LinalgError> {
        let matrix = value.into_matrix()?;
        let result = matrix.inverse_exact()?.ok_or(LinalgError::SingularMatrix)?;
        Ok(RationalMatrixValue::from_matrix(result))
    }

    pub fn add(
        value: RationalMatrixValue,
        b: RationalMatrixValue,
    ) -> std::result::Result<RationalMatrixValue, LinalgError> {
        let result = value.into_matrix()?.checked_add(&b.into_matrix()?)?;
        Ok(RationalMatrixValue::from_matrix(result))
    }

    pub fn mul(
        value: RationalMatrixValue,
        b: RationalMatrixValue,
    ) -> std::result::Result<RationalMatrixValue, LinalgError> {
        let result = value.into_matrix()?.checked_mul(&b.into_matrix()?)?;
        Ok(RationalMatrixValue::from_matrix(result))
    }

    pub fn transpose(
        value: RationalMatrixValue,
    ) -> std::result::Result<RationalMatrixValue, LinalgError> {
        Ok(RationalMatrixValue::from_matrix(
            value.into_matrix()?.transpose(),
        ))
    }
}

impl RationalMatrixApi {
    /// Construct a zero-filled rational matrix.  `usize` values intentionally
    /// cross the generated WASM boundary as native JavaScript numbers.
    pub fn zeros(rows: usize, cols: usize) -> Matrix<Rational> {
        Matrix::zeros(rows, cols)
    }

    /// Return the matrix row count as a native JavaScript number.
    pub fn rows(a: Matrix<Rational>) -> usize {
        a.rows
    }

    /// Return a dependency-crate value through the generated string boundary.
    pub fn first(a: Matrix<Rational>) -> Rational {
        a[(0, 0)].clone()
    }

    pub fn inverse(a: Matrix<Rational>) -> std::result::Result<Matrix<Rational>, LinalgError> {
        a.inverse_exact()?.ok_or(LinalgError::SingularMatrix)
    }

    pub fn add(
        a: Matrix<Rational>,
        b: Matrix<Rational>,
    ) -> std::result::Result<Matrix<Rational>, LinalgError> {
        a.checked_add(&b)
    }

    pub fn mul(
        a: Matrix<Rational>,
        b: Matrix<Rational>,
    ) -> std::result::Result<Matrix<Rational>, LinalgError> {
        a.checked_mul(&b)
    }

    pub fn transpose(a: Matrix<Rational>) -> Matrix<Rational> {
        a.transpose()
    }
}
