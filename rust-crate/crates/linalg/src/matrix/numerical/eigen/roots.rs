use super::*;

impl Matrix<f64> {
    // ---- フォールバック: 係数法 + 多項式根（Durand–Kerner） + 複素ガウス消去 ----
    pub(super) fn characteristic_polynomial_coeffs(a: &Matrix<f64>) -> Vec<f64> {
        // Faddeev–LeVerrier: det(λI - A) = λ^n + c1 λ^{n-1} + ... + c_n
        // B0 = 0, c0 = 1;  Bk = A (B_{k-1} + c_{k-1} I),  ck = -(1/k) tr(Bk)
        let n = a.rows;
        let mut coeffs = vec![0.0; n + 1];
        coeffs[0] = 1.0;
        if n == 0 {
            return coeffs;
        }
        let mut b = Matrix::<f64>::zeros(n, n); // B0 = 0
        let mut c_prev = 1.0; // c0
        for (k, coeff) in coeffs.iter_mut().enumerate().take(n + 1).skip(1) {
            // Bk = A (B_{k-1} + c_{k-1} I)
            let mut inner = b.clone();
            for i in 0..n {
                inner[(i, i)] += c_prev;
            }
            b = a * &inner;
            let trace = (0..n).map(|i| b[(i, i)]).sum::<f64>();
            let ck = -trace / (k as f64);
            *coeff = ck;
            c_prev = ck;
        }
        coeffs
    }

    pub(super) fn poly_eval_complex(coeffs: &[f64], z: Complex<f64>) -> Complex<f64> {
        // Horner 法: c0 z^n + c1 z^{n-1} + ... + c_n
        let mut acc = Complex::new(0.0, 0.0);
        for &c in coeffs.iter() {
            acc = acc * z + Complex::new(c, 0.0);
        }
        acc
    }

    fn find_roots_durand_kerner(coeffs: &[f64]) -> Vec<Complex<f64>> {
        let n = coeffs.len() - 1;
        let r = 1.0 + coeffs.iter().skip(1).map(|c| c.abs()).fold(0.0, f64::max);
        let two_pi = std::f64::consts::PI * 2.0;
        let mut roots: Vec<Complex<f64>> = (0..n)
            .map(|k| Complex::from_polar(r, two_pi * (k as f64) / (n as f64)))
            .collect();

        let max_iter = 4000usize;
        let tol = 1e-12;
        for _ in 0..max_iter {
            let mut max_delta = 0.0;
            for i in 0..n {
                let zi = roots[i];
                let fzi = Self::poly_eval_complex(coeffs, zi);
                // 既存の他根との差の積
                let mut denom = Complex::new(1.0, 0.0);
                for (j, root) in roots.iter().enumerate() {
                    if i != j {
                        denom *= zi - root;
                    }
                }
                if denom.norm() == 0.0 {
                    continue;
                }
                let delta = fzi / denom;
                roots[i] -= delta;
                let dn = delta.norm();
                if dn > max_delta {
                    max_delta = dn;
                }
            }
            if max_delta < tol {
                break;
            }
        }
        roots
    }

    fn nullspace_vector_complex(
        m: &Matrix<Complex<f64>>,
        tol: f64,
    ) -> Option<crate::Vector<Complex<f64>>> {
        let n = m.cols; // 方形を想定
        let mut a = m.clone();
        let mut pivots: Vec<Option<usize>> = vec![None; n];
        let mut row = 0;
        for col in 0..n {
            // ピボット探索
            let mut pivot_row = None;
            let mut max_norm = 0.0;
            for r in row..n {
                let val = a[(r, col)];
                let nm = val.norm();
                if nm > max_norm {
                    max_norm = nm;
                    pivot_row = Some(r);
                }
            }
            if let Some(pr) = pivot_row {
                if max_norm <= tol {
                    continue;
                }
                // 行交換
                if pr != row {
                    for j in 0..n {
                        a.data.swap(pr * n + j, row * n + j);
                    }
                }
                // 正規化
                let piv = a[(row, col)];
                for j in col..n {
                    a[(row, j)] /= piv;
                }
                // 前進消去
                for r in 0..n {
                    if r == row {
                        continue;
                    }
                    let factor = a[(r, col)];
                    if factor.norm() > 0.0 {
                        // 行 row の使用部分を一旦コピーして借用衝突を避ける
                        let mut row_slice: Vec<Complex<f64>> = Vec::with_capacity(n - col);
                        for j in col..n {
                            row_slice.push(a[(row, j)]);
                        }
                        for (offset, j) in (col..n).enumerate() {
                            a[(r, j)] -= factor * row_slice[offset];
                        }
                    }
                }
                pivots[col] = Some(row);
                row += 1;
                if row == n {
                    break;
                }
            }
        }

        // 自由変数を一つ選んで1にし、従属変数を解く
        // すべての列がピボット扱い（数値丸めで満ランクに見える）場合は、
        // 最後の列を自由変数としてフォールバック採用する。
        let free_col = (0..n)
            .find(|&c| pivots[c].is_none())
            .unwrap_or(n.saturating_sub(1));
        let mut v = crate::Vector::<Complex<f64>>::zeros(n);
        v[free_col] = Complex::new(1.0, 0.0);
        for col in (0..n).rev() {
            if let Some(r) = pivots[col] {
                let mut sum = Complex::new(0.0, 0.0);
                for j in (col + 1)..n {
                    sum += a[(r, j)] * v[j];
                }
                v[col] = -sum; // 係数は既に単位ピボット
            }
        }
        // 正規化
        let norm = v.data.iter().map(|z| z.norm_sqr()).sum::<f64>().sqrt();
        if norm > tol {
            for z in v.data.iter_mut() {
                *z /= norm;
            }
        }
        Some(v)
    }

    pub(super) fn eigen_decomposition_complex_via_roots(
        a: &Matrix<f64>,
    ) -> crate::Result<EigenComplex> {
        if !a.is_square() {
            return Err(crate::LinalgError::NotSquareMatrix);
        }
        let n = a.rows;
        if n == 0 {
            return Ok(EigenComplex {
                eigen_values: vec![],
                eigen_vectors: Matrix {
                    rows: 0,
                    cols: 0,
                    data: vec![],
                },
            });
        }
        let coeffs = Self::characteristic_polynomial_coeffs(a);
        // 小規模では Durand–Kerner を優先して安定に根を求める
        let mut eigs = Self::find_roots_durand_kerner(&coeffs);
        // ソート（実部→虚部）
        eigs.sort_by(|x, y| {
            x.re.partial_cmp(&y.re)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(x.im.partial_cmp(&y.im).unwrap_or(std::cmp::Ordering::Equal))
        });

        let a_c = a.to_complex();
        let mut vecs = Matrix::<Complex<f64>>::zeros(n, n);
        for (i, &lam) in eigs.iter().enumerate() {
            let mut m = a_c.clone();
            for d in 0..n {
                m[(d, d)] -= lam;
            }
            // 零空間ベクトルを段階的に緩い tol で試行
            let mut v_opt = None;
            for &tol in &[1e-10, 1e-8, 1e-6, 1e-4] {
                if let Some(v) = Self::nullspace_vector_complex(&m, tol) {
                    v_opt = Some(v);
                    break;
                }
            }
            let v = match v_opt {
                Some(v) => v,
                None => {
                    return Err(crate::LinalgError::InvalidArgument {
                        text: "Failed to compute complex nullspace vector".into(),
                    })
                }
            };
            vecs.set_col(i, &v)?;
        }

        Ok(EigenComplex {
            eigen_values: eigs,
            eigen_vectors: vecs,
        })
    }
}
