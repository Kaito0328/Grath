use super::*;

impl Matrix<f64> {
    pub(super) fn bidiagonalize(&self) -> crate::Result<(Matrix<f64>, Matrix<f64>, Matrix<f64>)> {
        let mut b = self.clone();
        let mut u = Matrix::identity(self.rows);
        let mut v = Matrix::identity(self.cols); // Vを直接計算する

        for k in 0..self.cols {
            // --- 1. 左からのHouseholder変換 (列をゼロにする) ---
            let x = b.partial_col(k, k, self.rows)?;
            if let Some(h_vec) = x.householder_vector() {
                // b = H * b
                b.apply_householder_transform(&h_vec, Direction::Left, k, k);
                // u = u * H (Hは対称なので H^T = H)
                u.apply_householder_transform(&h_vec, Direction::Right, 0, k);
            }

            // --- 2. 右からのHouseholder変換 (行をゼロにする) ---
            if k < self.cols - 2 {
                let y = b.partial_row(k, k + 1, self.cols)?;
                if let Some(h_vec) = y.householder_vector() {
                    // b = b * G
                    b.apply_householder_transform(&h_vec, Direction::Right, k, k + 1);
                    // v = v * G
                    v.apply_householder_transform(&h_vec, Direction::Right, 0, k + 1);
                }
            }
        }
        // SVDでは V が欲しいため、最初からVを計算して返す
        Ok((b, u, v))
    }

    pub fn solve_bidiagonal_svd(
        b: &mut Matrix<f64>,
        u: &mut Matrix<f64>,
        v: &mut Matrix<f64>,
    ) -> crate::Result<()> {
        // 元の A を保持（A = U B V^T）
        let u0 = u.clone();
        let b0 = b.clone();
        let v0t = v.transpose();
        let a0 = &(&u0 * &b0) * &v0t;

        let n = b.cols;
        if n == 0 {
            return Ok(());
        }
        let tol = 1e-12f64;
        let max_iter = 10_000usize;

        // 反復で対角化
        let mut d; // diag
        let mut e; // superdiag
        let mut k: isize = (n as isize) - 1; // active tail index
        let mut it = 0usize;
        loop {
            if k < 0 {
                break;
            }
            if it > max_iter {
                return Err(crate::LinalgError::InvalidArgument {
                    text: "Maximum iterations reached in solve_bidiagonal_svd".into(),
                });
            }
            it += 1;

            // バンド抽出
            let (dd, ee) = Self::extract_band_from_b(b);
            d = dd;
            e = ee;

            // 末尾のデフレーション
            while k as usize > 0 {
                let kk = (k - 1) as usize;
                if Self::is_small_e_index(kk, &d, &e, tol) {
                    // 反映
                    e[kk] = 0.0;
                    b[(kk, kk + 1)] = 0.0;
                    k -= 1;
                } else {
                    break;
                }
            }
            if k == 0 {
                break;
            }

            // 先頭側のスキップで l を決定
            let mut l: isize = 0;
            while (l as usize) < (k as usize) {
                let ll = l as usize;
                if Self::is_small_e_index(ll, &d, &e, tol) {
                    e[ll] = 0.0;
                    b[(ll, ll + 1)] = 0.0;
                    l += 1;
                } else {
                    break;
                }
            }
            if l as usize >= k as usize {
                k -= 1;
                continue;
            }

            // Wilkinson シフト計算
            let mu = Self::compute_wilkinson_shift(&d, &e, k as usize);

            // 1 スイープのバルジ追跡
            Self::bulge_chase_sweep(b, u, v, l as usize, k as usize, mu, n);

            // 小さい e を一括 0 反映
            let (mut d2, mut e2) = Self::extract_band_from_b(b);
            Self::zero_small_superdiag(b, &mut d2, &mut e2, tol);
        }

        // 対角正規化
        Self::ensure_nonnegative_diagonal(b, u);

        // U を A と V, σ から再構成
        Self::reconstruct_u_from_a_and_v(u, v, b, &a0)?;
        Ok(())
    }
    // --- helpers ---
    fn extract_band_from_b(b: &Matrix<f64>) -> (Vec<f64>, Vec<f64>) {
        let n = b.cols;
        let mut d = vec![0.0; n];
        let mut e = vec![0.0; n.saturating_sub(1)];
        for i in 0..n {
            d[i] = b[(i, i)];
            if i + 1 < n {
                e[i] = b[(i, i + 1)];
            }
        }
        (d, e)
    }

    fn is_small_e_index(i: usize, d: &[f64], e: &[f64], tol: f64) -> bool {
        if i >= e.len() {
            return true;
        }
        let ai = d[i].abs();
        let bi = if i + 1 < d.len() { d[i + 1].abs() } else { 0.0 };
        e[i].abs() <= tol.max(tol * (ai + bi))
    }

    fn compute_wilkinson_shift(d: &[f64], e: &[f64], k: usize) -> f64 {
        let km1 = k - 1;
        let a = d[km1] * d[km1] + if k >= 2 { e[km1 - 1] * e[km1 - 1] } else { 0.0 };
        let b2 = d[km1] * e[km1];
        let c = d[k] * d[k] + e[km1] * e[km1];
        let tr = a + c;
        let det = a * c - b2 * b2;
        let disc = (tr * tr - 4.0 * det).max(0.0).sqrt();
        let mu1 = 0.5 * (tr + disc);
        let mu2 = 0.5 * (tr - disc);
        if (c - mu1).abs() < (c - mu2).abs() {
            mu1
        } else {
            mu2
        }
    }

    fn bulge_chase_sweep(
        b: &mut Matrix<f64>,
        u: &mut Matrix<f64>,
        v: &mut Matrix<f64>,
        l: usize,
        k: usize,
        mu: f64,
        n: usize,
    ) {
        // 初期ベクトル
        let mut x = b[(l, l)] * b[(l, l)] - mu;
        let mut z = if l < n - 1 {
            b[(l, l)] * b[(l, l + 1)]
        } else {
            0.0
        };

        for i in l..k {
            // 右回転（列 i, i+1）
            let (cr, sr) = Self::calculate_givens_params(x, z);
            b.apply_right_givens_rotation(i, i + 1, cr, sr);
            v.apply_right_givens_rotation(i, i + 1, cr, sr);

            // 左回転（行 i, i+1）
            let a1 = b[(i, i)];
            let a2 = b[(i + 1, i)];
            let (cl, sl) = Self::calculate_left_givens_params(a1, a2);
            b.apply_left_givens_to_rows(i, i + 1, cl, sl);
            u.apply_left_givens_rotation(i, i + 1, cl, sl);

            // 次の (x, z)
            if i + 1 < n - 1 {
                let di1 = b[(i + 1, i + 1)];
                let ei1 = b[(i + 1, i + 2)];
                x = di1 * di1 - mu;
                z = di1 * ei1;
            }
        }
    }

    fn zero_small_superdiag(b: &mut Matrix<f64>, d: &mut [f64], e: &mut [f64], tol: f64) {
        let n = d.len();
        let mut to_zero: Vec<usize> = Vec::new();
        for i in 0..e.len() {
            let ai = d[i].abs();
            let bi = if i + 1 < n { d[i + 1].abs() } else { 0.0 };
            if e[i].abs() <= tol.max(tol * (ai + bi)) {
                to_zero.push(i);
            }
        }
        for &i in &to_zero {
            e[i] = 0.0;
            b[(i, i + 1)] = 0.0;
        }
    }

    fn ensure_nonnegative_diagonal(b: &mut Matrix<f64>, u: &mut Matrix<f64>) {
        let n = b.cols;
        for i in 0..n {
            if b[(i, i)] < 0.0 {
                b[(i, i)] = -b[(i, i)];
                for r in 0..u.rows {
                    u[(r, i)] = -u[(r, i)];
                }
            }
        }
    }
}
