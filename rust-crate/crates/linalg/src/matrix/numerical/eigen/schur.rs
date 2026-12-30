use super::*;

impl Matrix<f64> {
    /// 2x2行列の固有値を解析的に解く。
    fn solve_2x2_eigenvalues(a: f64, b: f64, c: f64, d: f64) -> (Complex<f64>, Complex<f64>) {
        let trace = a + d;
        let det = a * d - b * c;
        let discriminant = trace * trace - 4.0 * det;

        if discriminant >= 0.0 {
            let sqrt_disc = discriminant.sqrt();
            (
                Complex::new((trace + sqrt_disc) / 2.0, 0.0),
                Complex::new((trace - sqrt_disc) / 2.0, 0.0),
            )
        } else {
            let real_part = trace / 2.0;
            let imag_part = (-discriminant).sqrt() / 2.0;
            (
                Complex::new(real_part, imag_part),
                Complex::new(real_part, -imag_part),
            )
        }
    }

    /// 明示的なQR反復: H_k = R_k Q_k（トップレフト end×end）を繰り返し、デフレーションで end を縮める。
    pub(super) fn qr_iteration_to_schur(
        h: &mut Matrix<f64>,
        q: &mut Matrix<f64>,
        tol: f64,
    ) -> bool {
        let n = h.rows;
        let mut end = n;
        let max_iter = 5000usize;

        while end > 0 {
            let mut progressed = false;
            for _ in 0..max_iter {
                let Some(qr) = h.submatrix(0, end, 0, end).qr_decomposition().ok() else {
                    return false;
                };
                let q_step = qr.q;
                let r_step = qr.r;

                // H <- R Q をトップレフトに反映
                let rq = &r_step * &q_step;
                if h.set_submatrix(0, 0, &rq).is_err() {
                    return false;
                }

                // Q 累積
                let mut q_full = Matrix::identity(n);
                if q_full.set_submatrix(0, 0, &q_step).is_err() {
                    return false;
                }
                *q = &(*q) * &q_full;

                // 小さいサブ対角を0に
                for i in 1..end {
                    if h[(i, i - 1)].abs() <= tol * (h[(i, i)].abs() + h[(i - 1, i - 1)].abs()) {
                        h[(i, i - 1)] = 0.0;
                    }
                }

                // 末尾デフレーションのチェック（1x1 または 2x2）
                let m = end - 1;
                if m == 0 || h[(m, m - 1)] == 0.0 {
                    end -= 1;
                    progressed = true;
                    break;
                }
                if m > 0 && (m == 1 || h[(m - 1, m - 2)] == 0.0) {
                    end -= 2;
                    progressed = true;
                    break;
                }
            }
            if !progressed {
                return false;
            }
        }
        true
    }
    /// 実シュア形式 `t` の対角を走査し、1x1および2x2ブロックから固有値を抽出する。
    pub(super) fn extract_eigenvalues_from_schur(t: &Matrix<f64>, tol: f64) -> Vec<Complex<f64>> {
        let n = t.rows;
        let mut eigenvalues = Vec::with_capacity(n);
        let mut i = 0;
        while i < n {
            if i == n - 1 || t[(i + 1, i)].abs() < tol * (t[(i, i)].abs() + t[(i + 1, i + 1)].abs())
            {
                eigenvalues.push(Complex::new(t[(i, i)], 0.0));
                i += 1;
            } else {
                let a = t[(i, i)];
                let b = t[(i, i + 1)];
                let c = t[(i + 1, i)];
                let d = t[(i + 1, i + 1)];
                let (lambda1, lambda2) = Self::solve_2x2_eigenvalues(a, b, c, d);
                eigenvalues.push(lambda1);
                eigenvalues.push(lambda2);
                i += 2;
            }
        }
        eigenvalues
    }

    pub(super) fn compute_schur_eigenvectors(
        t: &Matrix<f64>,
        eigenvalues: &[Complex<f64>],
    ) -> Option<Matrix<Complex<f64>>> {
        let n = t.rows;
        let mut eigenvectors = Matrix::<Complex<f64>>::zeros(n, n);

        let mut i = n;
        while i > 0 {
            let lambda: Complex<f64>;
            let block_size: usize;

            if i == 1 || t[(i - 1, i - 2)].abs() < 1e-12 {
                block_size = 1;
                lambda = eigenvalues[i - 1];
            } else {
                block_size = 2;
                lambda = if eigenvalues[i - 1].im >= 0.0 {
                    eigenvalues[i - 1]
                } else {
                    eigenvalues[i - 2]
                };
            }

            let k = i - block_size;
            let mut y = Vector::<Complex<f64>>::zeros(n);

            if block_size == 1 {
                y[k] = Complex::new(1.0, 0.0);
                if k > 0 {
                    for j in (0..k).rev() {
                        let mut s = Complex::new(0.0, 0.0);
                        for l in (j + 1)..i {
                            s += t[(j, l)] * y[l];
                        }
                        let diag = Complex::new(t[(j, j)], 0.0) - lambda;
                        if diag.norm() < 1e-12 {
                            y[j] = Complex::new(1.0, 0.0);
                        } else {
                            y[j] = -s / diag;
                        }
                    }
                }
            } else {
                // block_size == 2
                let m = i - 1;
                let b11 = Complex::new(t[(k, k)], 0.0) - lambda;
                let b12 = Complex::new(t[(k, m)], 0.0);
                let b21 = Complex::new(t[(m, k)], 0.0);
                let b22 = Complex::new(t[(m, m)], 0.0) - lambda;

                if b11.norm() > b21.norm() {
                    y[k] = -b12 / b11;
                    y[m] = Complex::new(1.0, 0.0);
                } else {
                    y[k] = Complex::new(1.0, 0.0);
                    if b22.norm() < 1e-12 {
                        // b22がゼロに近い場合、b11*y[k] + b12*y[m] = 0 を使う
                        y[m] = if b12.norm() < 1e-12 {
                            Complex::new(0.0, 0.0)
                        } else {
                            -b11 / b12
                        };
                    } else {
                        y[m] = -b21 / b22;
                    }
                }

                // 後退代入
                if k > 0 {
                    for j in (0..k).rev() {
                        let mut s = Complex::new(0.0, 0.0);
                        // ★★★ バグ修正(1): ループ範囲を k..i に修正 ★★★
                        for l in k..i {
                            s += t[(j, l)] * y[l];
                        }
                        // ★★★ バグ修正(2): 対角項の計算を複素数で行う ★★★
                        let diag = Complex::new(t[(j, j)], 0.0) - lambda;
                        if diag.norm() < 1e-12 {
                            y[j] = Complex::new(1.0, 0.0);
                        } else {
                            y[j] = -s / diag;
                        }
                    }
                }
            }

            // ベクトルを正規化
            let norm = y.norm();
            if norm > 1e-12 {
                for val in y.data.iter_mut() {
                    *val /= norm;
                }
            }

            // 結果を格納
            eigenvectors.set_col(k, &y).ok()?;

            if block_size == 2 {
                let y_conj = y.map(|c| c.conj());
                eigenvectors.set_col(k + 1, &y_conj).ok()?;
            }

            i -= block_size;
        }

        Some(eigenvectors)
    }
}
