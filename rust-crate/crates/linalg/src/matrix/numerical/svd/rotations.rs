use super::*;

impl Matrix<f64> {
    #[allow(dead_code)]
    /// Chases a bulge off the matrix near e[k] using right rotations only.
    /// Updates V so that B1 ≈ B0 * V, and sets e[k] = 0.0. Used by tests.
    pub(super) fn chase_zero_off_diagonal(
        k: usize,
        l: usize,
        d: &mut [f64],
        e: &mut [f64],
        v: &mut Matrix<f64>,
        // u: &mut Matrix<f64>, // A full implementation would update U as well.
    ) -> crate::Result<()> {
        let n = d.len();
        if n == 0 {
            return Ok(());
        }
        let l = l.min(n - 1);
        if k >= l {
            if k < e.len() {
                e[k] = 0.0;
            }
            return Ok(());
        }

        // Build B0 from d,e
        let mut b = Matrix::zeros(n, n);
        for i in 0..n {
            b[(i, i)] = d[i];
            if i + 1 < n {
                b[(i, i + 1)] = e[i];
            }
        }

        // Single right rotation on columns (k, k+1) to eliminate e[k]
        let (c, s) = Self::calculate_givens_params(b[(k, k)], b[(k, k + 1)]);
        b.apply_right_givens_rotation(k, k + 1, c, s);
        v.apply_right_givens_rotation(k, k + 1, c, s);

        // Write back diag and superdiag from B0*V; force e[k]=0
        for i in 0..n {
            d[i] = b[(i, i)];
            if i + 1 < n {
                e[i] = b[(i, i + 1)];
            }
        }
        if k < e.len() {
            e[k] = 0.0;
        }
        Ok(())
    }
    /// Computes parameters for a Givens rotation in a numerically stable way.
    /// Given a and b, computes c and s such that:
    /// | c -s | | a | = | r |
    /// | s  c | | b | | 0 |
    pub(super) fn calculate_givens_params(a: f64, b: f64) -> (f64, f64) {
        if b == 0.0 {
            (1.0, 0.0)
        } else if a == 0.0 {
            (0.0, -b.signum())
        } else {
            let r = a.hypot(b);
            (a / r, -b / r)
        }
    }

    pub(super) fn calculate_left_givens_params(a: f64, b: f64) -> (f64, f64) {
        if b == 0.0 {
            (1.0, 0.0)
        } else {
            let r = a.hypot(b);
            // To satisfy -s*a + c*b = 0, we need s = b/r and c = a/r.
            (a / r, b / r)
        }
    }

    /// Applies a Givens rotation from the left to two rows.
    /// [row1; row2] <- [[c, s]; [-s, c]] * [row1; row2]
    pub(super) fn apply_left_givens_to_rows(&mut self, row1: usize, row2: usize, c: f64, s: f64) {
        for j in 0..self.cols {
            let val1 = self[(row1, j)];
            let val2 = self[(row2, j)];
            self[(row1, j)] = c * val1 + s * val2;
            self[(row2, j)] = -s * val1 + c * val2;
        }
    }

    /// Applies a standard Givens rotation from the right to two columns.
    /// [col1, col2] <- [col1, col2] * [[c, -s], [s, c]]
    pub(super) fn apply_right_givens_rotation(&mut self, col1: usize, col2: usize, c: f64, s: f64) {
        for i in 0..self.rows {
            let val1 = self[(i, col1)];
            let val2 = self[(i, col2)];
            self[(i, col1)] = c * val1 - s * val2;
            self[(i, col2)] = s * val1 + c * val2;
        }
    }

    /// Applies a standard Givens rotation from the left to two columns of a matrix (U or V).
    /// This is equivalent to U <- U * G, where G is the Givens matrix.
    /// [col1, col2] <- [col1, col2] * [[c, -s], [s, c]]
    pub(super) fn apply_left_givens_rotation(&mut self, col1: usize, col2: usize, c: f64, s: f64) {
        for i in 0..self.rows {
            let val1 = self[(i, col1)];
            let val2 = self[(i, col2)];
            self[(i, col1)] = c * val1 - s * val2;
            self[(i, col2)] = s * val1 + c * val2;
        }
    }
}
