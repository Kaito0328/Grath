use super::*;

impl<T: Field> Matrix<T> {
    pub fn forward_substitution(&self, b: &Vector<T>) -> Result<Vector<T>> {
        if self.rows != self.cols {
            return Err(LinalgError::DimensionMismatch {
                expected: "square matrix".to_string(),
                found: format!("{}x{}", self.rows, self.cols),
            });
        }
        if self.rows != b.len() {
            return Err(LinalgError::DimensionMismatch {
                expected: format!("{}-dimensional vector", self.rows),
                found: format!("{}-dimensional vector", b.len()),
            });
        }

        let mut x: Vector<T> = Vector::zeros(self.rows);
        for i in 0..self.rows {
            let mut sum = b[i].clone();
            for j in 0..i {
                sum = sum - self[(i, j)].clone() * x[j].clone();
            }
            let diag = self[(i, i)].clone();
            if diag.is_zero() {
                // num_traits::Zero を利用
                return Err(LinalgError::SingularMatrix); // 専用のエラーを返す
            }
            x[i] = sum / diag;
        }
        Ok(x)
    }

    pub fn backward_substitution(&self, b: &Vector<T>) -> Result<Vector<T>> {
        if self.rows != self.cols {
            return Err(LinalgError::DimensionMismatch {
                expected: "square matrix".to_string(),
                found: format!("{}x{}", self.rows, self.cols),
            });
        }
        if self.rows != b.len() {
            return Err(LinalgError::DimensionMismatch {
                expected: format!("{}-dimensional vector", self.rows),
                found: format!("{}-dimensional vector", b.len()),
            });
        }

        let mut x: Vector<T> = Vector::zeros(self.rows);
        for i in (0..self.rows).rev() {
            let mut sum = b[i].clone();
            for j in (i + 1)..self.rows {
                sum = sum - self[(i, j)].clone() * x[j].clone();
            }
            let diag = self[(i, i)].clone();
            if diag.is_zero() {
                // num_traits::Zero を利用
                return Err(LinalgError::SingularMatrix); // 専用のエラーを返す
            }
            x[i] = sum / diag;
        }
        Ok(x)
    }

    /// BasicLU（無ピボットLU）を使って A x = b を解く
    pub fn solve_with_basic_lu(&self, lu: &BasicLU<T>, b: &Vector<T>) -> Result<Vector<T>> {
        if !self.is_square() {
            return Err(LinalgError::NotSquareMatrix);
        }
        if self.rows != b.len() {
            return Err(LinalgError::DimensionMismatch {
                expected: format!("{}-dimensional vector", self.rows),
                found: format!("{}-dimensional vector", b.len()),
            });
        }
        // ピボットが無いので P*b は不要
        let y = lu.l.forward_substitution(b)?;
        let x = lu.u.backward_substitution(&y)?;
        Ok(x)
    }

    /// BasicLU（無ピボットLU）を使って A X = B を解く
    pub fn solve_matrix_with_basic_lu(&self, lu: &BasicLU<T>, b: &Matrix<T>) -> Result<Matrix<T>> {
        if !self.is_square() {
            return Err(LinalgError::NotSquareMatrix);
        }
        if self.rows != b.rows {
            return Err(LinalgError::DimensionMismatch {
                expected: format!("{}x? (rows match)", self.rows),
                found: format!("{}x{}", b.rows, b.cols),
            });
        }
        let n = self.rows;
        let m = b.cols;
        let mut x = Matrix::zeros(n, m);
        for j in 0..m {
            let bj = b.col(j)?;
            let y = lu.l.forward_substitution(&bj)?;
            let xj = lu.u.backward_substitution(&y)?;
            x.set_col(j, &xj)?;
        }
        Ok(x)
    }

    /// A x = b を Field 上で解く（ピボットなしLU使用）
    pub fn solve_generic(&self, b: &Vector<T>) -> Result<Vector<T>> {
        let lu = self.lu_decompose_basic()?;
        self.solve_with_basic_lu(&lu, b)
    }

    /// A X = B を Field 上で解く（Bは複数右辺）。X を返す。
    pub fn solve_matrix_generic(&self, b: &Matrix<T>) -> Result<Matrix<T>> {
        let lu = self.lu_decompose_basic()?;
        self.solve_matrix_with_basic_lu(&lu, b)
    }
}
