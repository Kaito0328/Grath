use super::*;

impl<T: Scalar> Matrix<T> {
    // zeros/identity は Ring 向けの実装（algebra/ring.rs）に集約しました。
    pub fn submatrix(
        &self,
        start_row: usize,
        end_row: usize,
        start_col: usize,
        end_col: usize,
    ) -> Matrix<T> {
        let data = (start_row..end_row)
            .flat_map(|i| (start_col..end_col).map(move |j| self[(i, j)].clone()))
            .collect();
        // 事前にサイズ計算済みなので直接構築（unwrap回避）
        Matrix {
            rows: end_row - start_row,
            cols: end_col - start_col,
            data,
        }
    }

    pub fn set_submatrix(
        &mut self,
        start_row: usize,
        start_col: usize,
        submatrix: &Matrix<T>,
    ) -> Result<()> {
        if start_row + submatrix.rows > self.rows || start_col + submatrix.cols > self.cols {
            return Err(LinalgError::IndexOutOfBounds {
                index: start_row + submatrix.rows,
                size: self.rows,
            });
        }
        for i in 0..submatrix.rows {
            for j in 0..submatrix.cols {
                self[(start_row + i, start_col + j)] = submatrix[(i, j)].clone();
            }
        }
        Ok(())
    }

    pub fn hstack(&self, other: &Matrix<T>) -> Result<Matrix<T>> {
        if other.rows != self.rows {
            return Err(LinalgError::DimensionMismatch {
                expected: format!("{} rows", self.rows),
                found: format!("{} rows", other.rows),
            });
        }
        let self_rows = self.data.chunks(self.cols);
        let other_rows = other.data.chunks(other.cols);
        let combined_data = self_rows
            .zip(other_rows)
            .flat_map(|(self_row, other_row)| {
                self_row.iter().cloned().chain(other_row.iter().cloned())
            })
            .collect();
        Matrix::new(self.rows, self.cols + other.cols, combined_data)
    }
    pub fn vstack(&self, other: &Matrix<T>) -> Result<Matrix<T>> {
        if other.cols != self.cols {
            return Err(LinalgError::DimensionMismatch {
                expected: format!("{} columns", self.cols),
                found: format!("{} columns", other.cols),
            });
        }
        let data = self
            .data
            .iter()
            .cloned()
            .chain(other.data.iter().cloned())
            .collect();
        Matrix::new(self.rows + other.rows, self.cols, data)
    }
}
