use num_complex::Complex;

use crate::{
    matrix::{numerical::QrDecomposition, Matrix},
    Vector,
};

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Eigen {
    pub eigen_values: Vec<f64>,
    pub eigen_vectors: Matrix<f64>,
}

// Complex<f64>はserdeサポートが必要なため、一時的にserde対応を省略
pub struct EigenComplex {
    pub eigen_values: Vec<Complex<f64>>,
    pub eigen_vectors: Matrix<Complex<f64>>,
}

pub trait EigenDecomposition {
    /// LU分解を行う。成功した場合はLU構造体を返す。
    /// 行列が正方行列でない場合はNoneを返す。
    fn eigen_decomposition(&self) -> crate::Result<Eigen>;
    fn eigen_decomposition_complex(&self) -> crate::Result<EigenComplex>;
}

impl EigenDecomposition for Matrix<f64> {
    fn eigen_decomposition(&self) -> crate::Result<Eigen> {
        // --- エッジケースの事前処理 (変更なし) ---
        if self.rows == 0 {
            return Ok(Eigen {
                eigen_values: vec![],
                eigen_vectors: Matrix {
                    rows: 0,
                    cols: 0,
                    data: vec![],
                },
            });
        }
        if !self.is_square() {
            return Err(crate::LinalgError::NotSquareMatrix);
        }
        if self.rows == 1 {
            return Ok(Eigen {
                eigen_values: vec![self[(0, 0)]],
                eigen_vectors: Matrix::identity(1),
            });
        }

        let n = self.rows;
        // Hessenberg 化して h を得る（固有値収束のために QR 反復はそのまま使う）
        let (mut h, _v_dummy) =
            self.to_hessenberg()
                .ok_or(crate::LinalgError::InvalidArgument {
                    text: "Hessenberg reduction failed".into(),
                })?; // v はここでは使わない（零空間で再構築する）
        let mut end = n;

        let max_total_iterations = 30 * n;
        let mut total_iterations = 0;

        while end > 1 {
            let m = end - 1;
            let mut iterations_since_deflation = 0;

            loop {
                if total_iterations >= max_total_iterations {
                    println!("Maximum total iterations reached, returning None.");
                    return Err(crate::LinalgError::InvalidArgument {
                        text: "Maximum total iterations reached".into(),
                    });
                }
                total_iterations += 1;
                iterations_since_deflation += 1;

                let tol = f64::EPSILON * (h[(m, m)].abs() + h[(m - 1, m - 1)].abs());
                if h[(m, m - 1)].abs() <= tol {
                    h[(m, m - 1)] = 0.0;
                    end -= 1;
                    break;
                }

                let shift: f64;
                if iterations_since_deflation > 10 {
                    shift = h[(m, m)] + 0.75 * h[(m, m - 1)].abs();
                    iterations_since_deflation = 0;
                } else {
                    let s = h[(m, m)];
                    let t = h[(m - 1, m - 1)];
                    let u = h[(m - 1, m)];
                    let p = h[(m, m - 1)];
                    let trace = t + s;
                    let det = t * s - u * p;
                    let discriminant = (trace * trace / 4.0) - det;

                    let mu1_denom = trace / 2.0 + discriminant.abs().sqrt().copysign(trace / 2.0);
                    let mu1 = if mu1_denom.abs() > 1e-14 {
                        mu1_denom
                    } else {
                        0.0
                    };
                    let mu2 = if mu1.abs() > 1e-14 { det / mu1 } else { 0.0 };
                    shift = if (mu1 - s).abs() < (mu2 - s).abs() {
                        mu1
                    } else {
                        mu2
                    };
                }

                let mut shifted_h = h.clone();
                for j in 0..end {
                    shifted_h[(j, j)] -= shift;
                }

                if let Ok(qr) = shifted_h.submatrix(0, end, 0, end).qr_decomposition() {
                    let q = qr.q;
                    let mut q_full = Matrix::identity(n);
                    q_full.set_submatrix(0, 0, &q)?;

                    h = &(&q_full.transpose() * &h) * &q_full;
                    // v は累積しない（零空間で固有ベクトルを再計算するため）
                } else {
                    return Err(crate::LinalgError::InvalidArgument {
                        text: "QR decomposition failed".into(),
                    });
                }
            }
        }

        // 固有値を対角から取得
        let eigenvalues_unsorted: Vec<f64> = (0..n).map(|i| h[(i, i)]).collect();

        // 各固有値について零空間を解いて固有ベクトルを得る
        let tol_ns = 1e-12;
        let mut eigenvectors_cols: Vec<crate::Vector<f64>> = Vec::with_capacity(n);
        for &lambda in &eigenvalues_unsorted {
            // B = A - lambda * I
            let mut b = self.clone();
            for i in 0..n {
                b[(i, i)] -= lambda;
            }
            // nullspace_vector を呼ぶ
            if let Some(vec) = b.nullspace_vector(tol_ns) {
                eigenvectors_cols.push(vec);
            } else {
                // 零空間が見つからなければ（数値的問題）、
                // 代替として単位ベクトルを返すか None にする。ここでは None を返す。
                return Err(crate::LinalgError::InvalidArgument {
                    text: "Failed to compute nullspace vector".into(),
                });
            }
        }

        // インデックスソート（固有値順）
        let mut indices: Vec<usize> = (0..n).collect();
        indices.sort_by(|&i, &j| {
            eigenvalues_unsorted[i]
                .partial_cmp(&eigenvalues_unsorted[j])
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        let final_eigenvalues: Vec<f64> =
            indices.iter().map(|&i| eigenvalues_unsorted[i]).collect();
        let mut final_eigenvectors = Matrix::<f64>::zeros(n, n);
        for (col_idx, &i) in indices.iter().enumerate() {
            final_eigenvectors.set_col(col_idx, &eigenvectors_cols[i])?;
        }

        Ok(Eigen {
            eigen_values: final_eigenvalues,
            eigen_vectors: final_eigenvectors,
        })
    }

    fn eigen_decomposition_complex(&self) -> crate::Result<EigenComplex> {
        // --- エッジケースの事前処理 (変更なし) ---
        if self.rows == 0 {
            return Ok(EigenComplex {
                eigen_values: vec![],
                eigen_vectors: Matrix {
                    rows: 0,
                    cols: 0,
                    data: vec![],
                },
            });
        }
        if !self.is_square() {
            return Err(crate::LinalgError::NotSquareMatrix);
        }
        // 小規模(<=4)では数値安定性を優先して多項式ルート法を採用
        if self.rows <= 4 {
            return Self::eigen_decomposition_complex_via_roots(self);
        }
        if self.rows == 1 {
            return Ok(EigenComplex {
                eigen_values: vec![Complex::new(self[(0, 0)], 0.0)],
                eigen_vectors: Matrix {
                    rows: 1,
                    cols: 1,
                    data: vec![Complex::new(1.0, 0.0)],
                },
            });
        }
        // 小規模行列に限定せず、まずはHessenberg+QRで試み、必要なら後段でフォールバック
        let n = self.rows;
        let (mut h, mut q) = self
            .to_hessenberg()
            .ok_or(crate::LinalgError::InvalidArgument {
                text: "Hessenberg reduction failed".into(),
            })?;
        if !Self::qr_iteration_to_schur(&mut h, &mut q, 1e-12) {
            // 最後の手段としてフォールバック
            return Self::eigen_decomposition_complex_via_roots(self);
        }
        let t = h; // 実シュア形式

        let eigenvalues_unsorted = Self::extract_eigenvalues_from_schur(&t, 1e-12);
        let schur_eigenvectors = match Self::compute_schur_eigenvectors(&t, &eigenvalues_unsorted) {
            Some(y) => y,
            None => return Self::eigen_decomposition_complex_via_roots(self),
        };
        let eigenvectors_unsorted = &q.to_complex() * &schur_eigenvectors;

        // 固有値と固有ベクトルを (実部→虚部) で安定ソート
        let mut pairs: Vec<(Complex<f64>, crate::Vector<Complex<f64>>)> = Vec::with_capacity(n);
        for (val, i) in eigenvalues_unsorted.into_iter().zip(0..n) {
            let col = match eigenvectors_unsorted.col(i) {
                Ok(c) => c,
                Err(_) => {
                    return Err(crate::LinalgError::InvalidArgument {
                        text: "Failed to extract eigenvector column".into(),
                    })
                }
            };
            pairs.push((val, col));
        }
        pairs.sort_by(|(val_a, _), (val_b, _)| {
            val_a
                .re
                .partial_cmp(&val_b.re)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(
                    val_a
                        .im
                        .partial_cmp(&val_b.im)
                        .unwrap_or(std::cmp::Ordering::Equal),
                )
        });

        let final_eigenvalues: Vec<Complex<f64>> = pairs.iter().map(|(val, _)| *val).collect();
        let mut final_eigenvectors = Matrix::<Complex<f64>>::zeros(n, n);
        for (i, (_, vec)) in pairs.iter().enumerate() {
            final_eigenvectors.set_col(i, vec)?;
        }

        // 追加の健全性チェック(1): 特性多項式 p(λ) の評価で固有値の妥当性を確認
        // 数値的に信頼できない場合はフォールバックへ切り替える
        let coeffs = Self::characteristic_polynomial_coeffs(self);
        let max_poly_resid = final_eigenvalues
            .iter()
            .map(|&lam| Self::poly_eval_complex(&coeffs, lam).norm())
            .fold(0.0_f64, f64::max);

        // 残差が悪ければフォールバック
        let a_c = self.to_complex();
        let mut d = Matrix::zeros(n, n);
        for i in 0..n {
            d[(i, i)] = final_eigenvalues[i];
        }
        let resid = (&a_c * &final_eigenvectors - &final_eigenvectors * &d)
            .data
            .iter()
            .map(|z| z.norm_sqr())
            .sum::<f64>()
            .sqrt();
        if resid.is_finite() && resid < 1e-6 && max_poly_resid < 1e-6 {
            Ok(EigenComplex {
                eigen_values: final_eigenvalues,
                eigen_vectors: final_eigenvectors,
            })
        } else {
            Self::eigen_decomposition_complex_via_roots(self)
        }
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod tests_complex;

mod roots;
mod schur;
