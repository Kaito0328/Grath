use num_complex::Complex;

use crate::{
    matrix::numerical::{EigenDecomposition, QrDecomposition},
    Matrix, Vector,
};

fn capprox(a: Complex<f64>, b: Complex<f64>, tol: f64) -> bool {
    (a - b).norm() <= tol
}

fn vnorm(v: &Vector<Complex<f64>>) -> f64 {
    v.data.iter().map(|z| z.norm_sqr()).sum::<f64>().sqrt()
}

fn make_lambda(eigs: &[Complex<f64>]) -> Matrix<Complex<f64>> {
    let n = eigs.len();
    let mut d = Matrix::zeros(n, n);
    for i in 0..n {
        d[(i, i)] = eigs[i];
    }
    d
}

#[test]
fn test_eigen_decomposition_complex_rotation_2x2() {
    // 回転行列 [[0, -1],[1, 0]] -> 固有値は ±i
    let a = Matrix::new(2, 2, vec![0.0, -1.0, 1.0, 0.0]).unwrap();
    let res = a.eigen_decomposition_complex().expect("complex eig failed");

    // 固有値のチェック（順序は未定なのでソート）
    let mut got = res.eigen_values.clone();
    got.sort_by(|x, y| {
        x.re.partial_cmp(&y.re)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(x.im.partial_cmp(&y.im).unwrap_or(std::cmp::Ordering::Equal))
    });
    assert!(capprox(got[0], Complex::new(0.0, -1.0), 1e-8));
    assert!(capprox(got[1], Complex::new(0.0, 1.0), 1e-8));

    // A v ≈ λ v を各列で検証
    let a_c = a.to_complex();
    for (j, eigenvalue) in got.iter().enumerate() {
        let vj = res.eigen_vectors.col(j).unwrap();
        let av = &a_c * &vj;
        let lv = &vj * eigenvalue; // got[j] の代わりに enumerate で得た値を使用
        let err = vnorm(&(&av - &lv));
        assert!(err < 1e-6, "residual too large: {err}");
    }
}

#[test]
fn test_eigen_decomposition_complex_block_diag_rot_plus_scalar() {
    // A = blockdiag([[0,-1],[1,0]], [2]) -> 固有値 {±i, 2}
    let a = Matrix::new(
        3,
        3,
        vec![
            0.0, -1.0, 0.0, //
            1.0, 0.0, 0.0, //
            0.0, 0.0, 2.0,
        ],
    )
    .unwrap();

    let res = a.eigen_decomposition_complex().expect("complex eig failed");

    // 固有値集合の一致を確認
    let mut got = res.eigen_values.clone();
    got.sort_by(|x, y| {
        x.re.partial_cmp(&y.re)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(x.im.partial_cmp(&y.im).unwrap_or(std::cmp::Ordering::Equal))
    });
    let mut exp = [
        Complex::new(0.0, -1.0),
        Complex::new(0.0, 1.0),
        Complex::new(2.0, 0.0),
    ];
    exp.sort_by(|x, y| {
        x.re.partial_cmp(&y.re)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(x.im.partial_cmp(&y.im).unwrap_or(std::cmp::Ordering::Equal))
    });
    for (g, e) in got.iter().zip(exp.iter()) {
        assert!(capprox(*g, *e, 1e-8), "expected {e}, got {g}");
    }

    // AV ≈ VΛ の残差チェック
    let a_c = a.to_complex();
    let v = res.eigen_vectors;
    let lambda = make_lambda(&got);
    let lhs = &a_c * &v;
    let rhs = &v * &lambda;
    for i in 0..3 {
        for j in 0..3 {
            assert!(
                (lhs[(i, j)] - rhs[(i, j)]).norm() < 1e-6,
                "AV ≈ VΛ mismatch at ({i},{j})",
            );
        }
    }
}

#[test]
fn test_extract_eigenvalues_from_schur() {
    // 準上三角 (実シュア形式) を手で構成：上左に 2x2 回転ブロック、右下に 1x1
    let t = Matrix::new(
        3,
        3,
        vec![
            0.0, -1.0, 0.0, //
            1.0, 0.0, 0.0, //
            0.0, 0.0, 2.0,
        ],
    )
    .unwrap();

    let eigs = Matrix::<f64>::extract_eigenvalues_from_schur(&t, 1e-12);
    let mut got = eigs.clone();
    got.sort_by(|x, y| {
        x.re.partial_cmp(&y.re)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(x.im.partial_cmp(&y.im).unwrap_or(std::cmp::Ordering::Equal))
    });

    let mut exp = [
        Complex::new(0.0, -1.0),
        Complex::new(0.0, 1.0),
        Complex::new(2.0, 0.0),
    ];
    exp.sort_by(|x, y| {
        x.re.partial_cmp(&y.re)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(x.im.partial_cmp(&y.im).unwrap_or(std::cmp::Ordering::Equal))
    });

    for (g, e) in got.iter().zip(exp.iter()) {
        assert!(capprox(*g, *e, 1e-10));
    }
}

#[test]
fn test_qr_iteration_to_schur_keeps_quasi_upper_triangular() {
    // 既に準上三角の行列（2x2 回転ブロック + 1x1）
    let mut h = Matrix::new(
        3,
        3,
        vec![
            0.0, -1.0, 0.0, //
            1.0, 0.0, 0.0, //
            0.0, 0.0, 2.0,
        ],
    )
    .unwrap();
    let mut q = Matrix::identity(3);

    let ok = Matrix::<f64>::qr_iteration_to_schur(&mut h, &mut q, 1e-12);
    assert!(ok, "QR iteration did not converge");

    // 準上三角性: 対角より2つ以上下は ~0
    for i in 0..h.rows {
        for j in 0..h.cols {
            if i > j + 1 {
                assert!(h[(i, j)].abs() < 1e-10, "H({i},{j}) not ~0");
            }
        }
    }
}

#[test]
fn test_compute_schur_eigenvectors_satisfy_relation() {
    // T は実シュア形式（2x2 複素対ブロック + 1x1 実固有値）
    let t = Matrix::new(
        3,
        3,
        vec![
            0.0, -1.0, 0.0, //
            1.0, 0.0, 0.0, //
            0.0, 0.0, 2.0,
        ],
    )
    .unwrap();
    let eigs = Matrix::<f64>::extract_eigenvalues_from_schur(&t, 1e-12);
    let y = Matrix::<f64>::compute_schur_eigenvectors(&t, &eigs).expect("Y compute failed");

    // T_c Y ≈ Y Λ を確認
    let t_c = t.to_complex();
    let lambda = make_lambda(&eigs);
    let lhs = &t_c * &y;
    let rhs = &y * &lambda;

    for i in 0..3 {
        for j in 0..3 {
            assert!(
                (lhs[(i, j)] - rhs[(i, j)]).norm() < 1e-6,
                "T Y ≈ Y Λ mismatch at ({i},{j})",
            );
        }
    }
}

mod large_cases;
