use crate::matrix::numerical::{EigenDecomposition, QrDecomposition};
use crate::matrix::Matrix;
use crate::{Direction, Vector};

#[cfg(test)]
mod tests;

#[derive(Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Svd {
    pub u: Matrix<f64>,
    pub sigma: Vector<f64>,
    pub v: Matrix<f64>,
}

impl Svd {
    pub fn sort(&mut self) -> crate::Result<()> {
        let mut pairs: Vec<_> = self.sigma.data.iter().cloned().enumerate().collect();
        pairs.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

        let mut new_sigma = vec![0.0; self.sigma.dim()];
        let mut new_u = Matrix::zeros(self.u.rows, self.u.cols);
        let mut new_v = Matrix::zeros(self.v.rows, self.v.cols);

        // 並べ替え対象は特異値数 n 列分のみ
        for (new_idx, (old_idx, val)) in pairs.iter().enumerate() {
            new_sigma[new_idx] = *val;
            let u_col = self.u.col(*old_idx)?;
            new_u.set_col(new_idx, &u_col)?;
            let v_col = self.v.col(*old_idx)?;
            new_v.set_col(new_idx, &v_col)?;
        }

        // U の残り列（n..m-1）は元の直交基底をそのまま保持する
        let n = self.sigma.dim();
        for col in n..self.u.cols {
            let ucol = self.u.col(col)?;
            new_u.set_col(col, &ucol)?;
        }

        self.sigma.data = new_sigma;
        self.u = new_u;
        self.v = new_v;
        Ok(())
    }
}

pub trait SvdDeComposition {
    fn svd(&self) -> crate::Result<Svd>;
    fn simple_svd(&self) -> crate::Result<Svd>;
}

impl SvdDeComposition for Matrix<f64> {
    fn svd(&self) -> crate::Result<Svd> {
        if self.rows < self.cols {
            let svd_t = self.transpose().svd()?;
            return Ok(Svd {
                u: svd_t.v,
                sigma: svd_t.sigma,
                v: svd_t.u,
            });
        }

        let (mut b, mut u, mut v) = Self::bidiagonalize(self)?;
        Self::solve_bidiagonal_svd(&mut b, &mut u, &mut v)?;

        let mut sigma = Vector::new((0..self.cols).map(|i| b[(i, i)]).collect());

        for k in 0..sigma.dim() {
            if sigma[k] < 0.0 {
                sigma[k] = -sigma[k];
                let _ = u.scale_col(k, -1.0);
            }
        }

        let mut svd = Svd { u, sigma, v };
        svd.sort()?;

        Ok(svd)
    }
    fn simple_svd(&self) -> crate::Result<Svd> {
        if self.rows < self.cols {
            // Aが横長の行列(m < n)の場合、A^TのSVDを計算して結果を変換する
            let svd_t = self.transpose().svd()?;
            return Ok(Svd {
                u: svd_t.v,
                sigma: svd_t.sigma,
                v: svd_t.u,
            });
        }

        // 1. A^T * A の固有値問題を解く
        let ata = &self.transpose() * self;
        let eigen_decomp = ata.eigen_decomposition()?;
        let eigenvalues = eigen_decomp.eigen_values;
        let v_raw = eigen_decomp.eigen_vectors; // 固有値分解直後のV

        // 2. 固有値を降順にソートし、対応する固有ベクトルも並べ替える
        let mut pairs: Vec<_> = eigenvalues.into_iter().zip(0..v_raw.cols).collect();
        pairs.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));

        let mut sorted_v = Matrix::zeros(v_raw.rows, v_raw.cols);
        let mut sigma_vec = Vec::with_capacity(self.cols);

        for (i, (eigenval, original_idx)) in pairs.iter().enumerate() {
            let v_col = v_raw.col(*original_idx)?;
            sorted_v.set_col(i, &v_col)?; // この時点ではまだ正規化も直交化も不完全
            sigma_vec.push(eigenval.sqrt());
        }

        // ★★★ 変更点 ① ★★★
        // ソート後のV行列の直交性が崩れている可能性があるため、QR分解で直交性を回復させる
        // v_final は V^T ではなく V なので注意
        let qr = sorted_v.qr_decomposition()?;
        let v_final = qr.q;

        // 3. 特異値ベクトル Σ と 左特異ベクトル U を計算する
        let sigma = Vector::new(sigma_vec);
        let mut u = Matrix::zeros(self.rows, self.rows);

        for i in 0..self.cols {
            let sigma_i = sigma[i];
            let v_i = v_final.col(i)?;

            if sigma_i.abs() < 1e-14 {
                // 特異値がゼロの場合、グラム・シュミット法でUの基底を補充する
                // (この部分は元の堅牢な実装をそのまま利用)
                let mut new_basis_found = false;
                for k in 0..self.rows {
                    let mut candidate_vec = Vector::zeros(self.rows);
                    candidate_vec[k] = 1.0;
                    for j in 0..i {
                        let u_j = u.col(j)?;
                        let proj = u_j.dot(&candidate_vec);
                        candidate_vec = &candidate_vec - &(&u_j * proj);
                    }
                    let norm = candidate_vec.norm();
                    if norm > 1e-12 {
                        u.set_col(i, &(&candidate_vec * (1.0 / norm)))?;
                        new_basis_found = true;
                        break;
                    }
                }
                if !new_basis_found {
                    u.set_col(i, &Vector::zeros(self.rows))?;
                }
            } else {
                // u_i = A * v_i / sigma_i
                let u_i = self * &v_i * (1.0 / sigma_i);
                u.set_col(i, &u_i)?;
            }
        }

        // ★★★ 変更点 ② ★★★
        // 計算されたU行列の直交性が崩れている可能性があるため、QR分解で直交性を回復させる
        let qr = if self.rows == self.cols {
            // Aが正方行列の場合、uは正方行列なのでそのままQR分解
            u.qr_decomposition()?
        } else {
            // Aが縦長行列(m > n)の場合、uはm x mだが最初のn列しか計算していない。
            // そのため、計算済みのn列部分だけを直交化し、残りのm-n列を補完する必要がある。
            // ここでは簡単のため、m x n のU行列を返すことを想定し、
            // Uの最初のn列部分でQR分解を行う。
            // (もしm x mのUが必要な場合は、残りの列を埋める処理が必要)
            let u_sub = u.submatrix(0, self.rows, 0, self.cols);
            u_sub.qr_decomposition()?
        };

        let u_final = qr.q; // QR分解後のU行列

        Ok(Svd {
            u: u_final,
            sigma,
            v: v_final,
        })
    }
}

impl Matrix<f64> {
    fn reconstruct_u_from_a_and_v(
        u: &mut Matrix<f64>,
        v: &Matrix<f64>,
        b: &Matrix<f64>,
        a0: &Matrix<f64>,
    ) -> crate::Result<()> {
        let m = u.rows;
        let n = b.cols;
        let mut u_new = Matrix::<f64>::zeros(m, m);
        let eps = 1e-14;

        // まず、非ゼロ特異値に対応する列を設定
        for i in 0..n {
            let sigma_i = b[(i, i)].abs();
            if sigma_i > eps {
                let v_i = v.col(i)?;
                let mut u_i = a0 * &v_i; // m x 1
                let inv = 1.0 / sigma_i;
                for r in 0..m {
                    u_i[r] *= inv;
                }
                // 正規化
                let norm = u_i.norm();
                if norm > eps {
                    for r in 0..m {
                        u_i[r] /= norm;
                    }
                }
                u_new.set_col(i, &u_i)?;
            }
        }

        // 未設定列（ゼロ特異値列を含む）と残り列を直交補完で埋める
        for target_col in 0..m {
            let col = u_new.col(target_col)?;
            if col.norm() > 1e-12 {
                continue; // すでに設定済み
            }
            // 標準基底から開始し、既存の全列に対して直交化
            let mut cand = Vector::<f64>::zeros(m);
            cand[target_col.min(m - 1)] = 1.0;
            for j in 0..m {
                let cj = u_new.col(j)?;
                let nj = cj.norm();
                if nj <= 1e-12 {
                    continue;
                }
                let proj = cj.dot(&cand);
                for r in 0..m {
                    cand[r] -= cj[r] * proj;
                }
            }
            let norm = cand.norm();
            if norm > 1e-12 {
                for r in 0..m {
                    cand[r] /= norm;
                }
                u_new.set_col(target_col, &cand)?;
            }
        }
        *u = u_new;
        Ok(())
    }
}

mod bidiagonal;
mod rotations;
