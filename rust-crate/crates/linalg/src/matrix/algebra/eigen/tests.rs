use super::*;
use crate::Matrix;
use algebraic::expr::SymbolicExpr;
use num_traits::One;

#[test]
fn test_eigen_decompose_exact_symbolic_2x2_general() {
    // a, b; c, d のケース
    let a = SymbolicExpr::Symbol("a".to_string());
    let b = SymbolicExpr::Symbol("b".to_string());
    let c = SymbolicExpr::Symbol("c".to_string());
    let d = SymbolicExpr::Symbol("d".to_string());
    let m = Matrix::new(
        2,
        2,
        vec![
            SymbolicComplex::from_real(a.clone()),
            SymbolicComplex::from_real(b.clone()),
            SymbolicComplex::from_real(c.clone()),
            SymbolicComplex::from_real(d.clone()),
        ],
    )
    .unwrap();

    let deco = m.eigen_decompose_exact().unwrap();
    assert_eq!(deco.values.len(), 2);
    assert_eq!(deco.vectors.rows, 2);
    assert_eq!(deco.vectors.cols, 2);

    // 固有ベクトルが0になっていないかチェック
    for j in 0..2 {
        let col = deco.vectors.col(j).unwrap();
        assert!(!col[0].is_zero() || !col[1].is_zero());
    }
}

#[test]
fn test_eigen_decompose_exact_symbolic_diag() {
    let one = SymbolicExpr::int(1);
    let two = SymbolicExpr::int(2);
    let zero = SymbolicExpr::int(0);
    let m = Matrix::new(
        2,
        2,
        vec![
            SymbolicComplex::from_real(one.clone()),
            SymbolicComplex::from_real(zero.clone()),
            SymbolicComplex::from_real(zero.clone()),
            SymbolicComplex::from_real(two.clone()),
        ],
    )
    .unwrap();

    let deco = m.eigen_decompose_exact().unwrap();
    assert_eq!(deco.values.len(), 2);

    let v0 = deco.values[0].re.clone().simplify();
    let v1 = deco.values[1].re.clone().simplify();
    assert!((v0 == one && v1 == two) || (v0 == two && v1 == one));

    // Vectors should be [1, 0] and [0, 1]
    assert_eq!(deco.vectors.rows, 2);
    assert_eq!(deco.vectors.cols, 2);
    // Check if diagonal or permutation of identity
    let v = deco.vectors;
    assert!(
        (v[(0, 0)].is_one() && v[(1, 1)].is_one()) || (v[(0, 1)].is_one() && v[(1, 0)].is_one())
    );
}
