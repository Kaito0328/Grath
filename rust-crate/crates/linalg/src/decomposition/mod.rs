//! 行列分解の境界型。数値計算と厳密計算でセルの表現を分ける。
mod exact;
mod numeric;

pub use exact::*;
pub use numeric::*;

use crate::{LinalgError, Matrix, Scalar};

fn matrix_from_rows<T, U: Scalar>(
    rows: Vec<Vec<T>>,
    mut convert: impl FnMut(T) -> std::result::Result<U, String>,
) -> crate::Result<Matrix<U>> {
    let width = rows.first().map_or(0, Vec::len);
    if width == 0 || rows.iter().any(|row| row.len() != width) {
        return Err(LinalgError::InvalidArgument {
            text: "expected a non-empty rectangular matrix".into(),
        });
    }
    let height = rows.len();
    let mut data = Vec::with_capacity(height * width);
    for (i, row) in rows.into_iter().enumerate() {
        for (j, cell) in row.into_iter().enumerate() {
            data.push(
                convert(cell).map_err(|reason| LinalgError::InvalidArgument {
                    text: format!("invalid cell ({i}, {j}): {reason}"),
                })?,
            );
        }
    }
    Matrix::new(height, width, data)
}

fn rows<T, U>(matrix: &Matrix<T>, convert: impl Fn(&T) -> U) -> Vec<Vec<U>> {
    if matrix.cols == 0 {
        return vec![];
    }
    matrix
        .data
        .chunks(matrix.cols)
        .map(|row| row.iter().map(&convert).collect())
        .collect()
}
