use num_traits::Float;

use crate::matrix::{
    numerical::{svd::Svd, SvdDeComposition},
    Matrix,
};

fn approx(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}
fn assert_orthogonal(a: &Matrix<f64>, tol: f64, msg: &str) {
    let identity = Matrix::identity(a.cols);
    let a_t_a = &a.transpose() * a;
    assert_matrix_approx_eq(&identity, &a_t_a, tol, msg);
}

/// 2つの行列が近似的に等しいかをチェックする
fn assert_matrix_approx_eq(a: &Matrix<f64>, b: &Matrix<f64>, tol: f64, msg: &str) {
    assert_eq!(a.rows, b.rows, "Matrix dimensions differ (rows)");
    assert_eq!(a.cols, b.cols, "Matrix dimensions differ (cols)");
    for i in 0..a.rows {
        for j in 0..a.cols {
            if (a[(i, j)] - b[(i, j)]).abs() > tol {
                panic!(
                    "{}: mismatch at ({}, {}): {} vs {} (tol={})",
                    msg,
                    i,
                    j,
                    a[(i, j)],
                    b[(i, j)],
                    tol
                );
            }
        }
    }
}

/// SVDの結果を検証するためのヘルパー関数
fn validate_svd(a: &Matrix<f64>, svd_result: &Svd) {
    let u = &svd_result.u;
    let sigma_vec = &svd_result.sigma;
    let v = &svd_result.v;

    // 1. UとVの直交性をチェック
    assert_orthogonal(u, 1e-10, "U is not orthogonal");
    assert_orthogonal(v, 1e-10, "V is not orthogonal");

    // 2. 特異値が非負で降順にソートされているかチェック
    for i in 0..sigma_vec.dim() - 1 {
        assert!(
            sigma_vec[i] >= sigma_vec[i + 1],
            "Sigma is not sorted descending"
        );
        assert!(sigma_vec[i + 1] >= -1e-12, "A singular value is negative");
    }
    if sigma_vec.dim() > 0 {
        assert!(
            sigma_vec[0] >= -1e-12,
            "The first singular value is negative"
        );
    }

    // 3. 元の行列Aを復元して比較
    let mut s_mat = Matrix::zeros(u.cols, v.cols);
    for i in 0..sigma_vec.dim() {
        s_mat[(i, i)] = sigma_vec[i];
    }

    let a_reconstructed = &(u * &s_mat) * &v.transpose();

    assert_matrix_approx_eq(a, &a_reconstructed, 1e-9, "A ≈ UΣV^T");
}

fn build_bidiagonal(d: &[f64], e: &[f64]) -> Matrix<f64> {
    let n = d.len();
    let mut b = Matrix::zeros(n, n);
    for i in 0..n {
        b[(i, i)] = d[i];
        if i + 1 < n {
            b[(i, i + 1)] = e[i];
        }
    }
    b
}

#[test]
fn test_calculate_givens_params_properties() {
    let cases = vec![
        (3.0, 4.0),
        (0.0, 5.0),
        (5.0, 0.0),
        (1e-12, 1e-9),
        (1e9, -1e8),
    ];
    for (a, b) in cases {
        let (c, s) = Matrix::<f64>::calculate_givens_params(a, b);
        let norm_cs = c * c + s * s;
        let r = c * a - s * b;
        let z = s * a + c * b;
        println!("a={a}, b={b}, c={c}, s={s}, r={r}, z={z}, c^2+s^2={norm_cs}");
        assert!(approx(norm_cs, 1.0, 1e-12));
        assert!(z.abs() < 1e-10, "second component not ~0");
        // r は ||(a,b)|| に一致（符号は定義に依存）
        assert!(approx(r.abs(), a.hypot(b), 1e-10));
    }
}

#[test]
fn test_apply_right_givens_rotation_columns() {
    let mut m = Matrix::new(
        3,
        3,
        vec![
            1.0, 2.0, 3.0, //
            4.0, 5.0, 6.0, //
            7.0, 8.0, 9.0,
        ],
    )
    .unwrap();
    let c = 0.6;
    let s = 0.8;

    let before_c1 = (0..m.rows).map(|i| m[(i, 1)]).collect::<Vec<_>>();
    let before_c2 = (0..m.rows).map(|i| m[(i, 2)]).collect::<Vec<_>>();

    m.apply_right_givens_rotation(1, 2, c, s);

    for i in 0..m.rows {
        let exp1 = c * before_c1[i] - s * before_c2[i];
        let exp2 = s * before_c1[i] + c * before_c2[i];
        println!(
            "row={i}, exp1={exp1}, got1={}, exp2={exp2}, got2={}",
            m[(i, 1)],
            m[(i, 2)]
        );
        assert!(approx(m[(i, 1)], exp1, 1e-12));
        assert!(approx(m[(i, 2)], exp2, 1e-12));
    }
}

#[test]
fn test_apply_left_givens_rotation_columns() {
    let mut u = Matrix::new(
        3,
        3,
        vec![
            3.0, 1.0, -1.0, //
            -2.0, 0.5, 4.0, //
            1.0, -3.0, 2.0,
        ],
    )
    .unwrap();
    let c = 0.8;
    let s = -0.6;

    let before_c0 = (0..u.rows).map(|i| u[(i, 0)]).collect::<Vec<_>>();
    let before_c2 = (0..u.rows).map(|i| u[(i, 2)]).collect::<Vec<_>>();

    u.apply_left_givens_rotation(0, 2, c, s);

    for i in 0..u.rows {
        let exp0 = c * before_c0[i] - s * before_c2[i];
        let exp2 = s * before_c0[i] + c * before_c2[i];
        println!(
            "row={i}, exp0={exp0}, got0={}, exp2={exp2}, got2={}",
            u[(i, 0)],
            u[(i, 2)]
        );
        assert!(approx(u[(i, 0)], exp0, 1e-12));
        assert!(approx(u[(i, 2)], exp2, 1e-12));
    }
}

// qr_step は削除したため、その専用テストも削除

#[test]
fn test_chase_zero_off_diagonal_preserves_relation_and_sets_zero() {
    let mut d = vec![2.0, -1.0, 0.5];
    let mut e = vec![0.25, 0.1];
    let b0 = build_bidiagonal(&d, &e);
    let mut v = Matrix::identity(3);

    Matrix::<f64>::chase_zero_off_diagonal(0, 2, &mut d, &mut e, &mut v).expect("chase failed");

    // e[0] は明示的に 0 に設定される
    println!("e after chase: {e:?}");
    assert!(approx(e[0], 0.0, 1e-15));

    println!("d after chase: {d:?}");
    println!("v after chase: {v:?}");

    // 直交性
    assert_orthogonal(&v, 1e-12, "V is not orthogonal");

    // 関係式: 右回転のみでは厳密な双対角を維持しないため、
    // B0*V の対角・超対角成分が b1 と一致することを確認する。
    let b1 = build_bidiagonal(&d, &e);
    let b0v = &b0 * &v;

    println!("B1 = {b1}");
    println!("B0 * V = {b0v}");
    for i in 0..b1.rows {
        // 対角
        assert!(
            approx(b1[(i, i)], b0v[(i, i)], 1e-8),
            "diag mismatch at {i}"
        );
        // 超対角
        if i + 1 < b1.cols {
            assert!(
                approx(b1[(i, i + 1)], b0v[(i, i + 1)], 1e-8),
                "superdiag mismatch at {i}"
            );
        }
    }
}

#[test]
fn test_bidiagonalize_gives_bidiagonal_and_relation() {
    // 縦長
    let a = Matrix::new(
        5,
        3,
        vec![
            2.0, -1.0, 0.0, //
            4.0, 1.0, -2.0, //
            0.0, 3.5, 1.0, //
            -2.0, 0.0, 1.0, //
            1.0, 2.0, 0.0,
        ],
    )
    .unwrap();

    let (b, u, v) = a.bidiagonalize().expect("bidiagonalize failed");
    println!("B=\n{b}");
    assert_orthogonal(&u, 1e-10, "U is not orthogonal");
    assert_orthogonal(&v, 1e-10, "V is not orthogonal");

    // 双対角性（対角と超対角以外は ~0）
    for i in 0..b.rows {
        for j in 0..b.cols {
            if !(i == j || (i + 1 == j)) {
                assert!(b[(i, j)].abs() < 1e-8, "B({}, {}) = {}", i, j, b[(i, j)]);
            }
        }
    }

    // B ≈ U^T A V
    let utav = &(&u.transpose() * &a) * &v;
    assert_matrix_approx_eq(&b, &utav, 1e-8, "B ≈ U^T A V");
}

mod reconstruction;
