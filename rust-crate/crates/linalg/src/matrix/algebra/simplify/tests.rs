use super::*;
use algebraic::expr::SymbolicExpr as E;

#[test]
fn test_extract_common_factor_rational() {
    let data = vec![E::int(2), E::int(4), E::int(6), E::int(8)];
    let m = Matrix::new(2, 2, data).unwrap();
    let (s, m_new) = extract_common_factor(&m);

    assert_eq!(s, E::int(2));
    assert_eq!(m_new[(0, 0)], E::int(1));
    assert_eq!(m_new[(0, 1)], E::int(2));
    assert_eq!(m_new[(1, 0)], E::int(3));
    assert_eq!(m_new[(1, 1)], E::int(4));
}

#[test]
fn test_extract_common_factor_symbolic() {
    let x = E::Symbol("x".to_string());
    let y = E::Symbol("y".to_string());

    // m = [[2x, 2y], [4x, 0]]
    let data = vec![
        E::mul(vec![E::int(2), x.clone()]),
        E::mul(vec![E::int(2), y.clone()]),
        E::mul(vec![E::int(4), x.clone()]),
        E::int(0),
    ];
    let m = Matrix::new(2, 2, data).unwrap();
    let (s, _m_new) = extract_common_factor(&m);

    // Common factor should be 2. (x and y are not common to all non-zero elements)
    assert_eq!(s, E::int(2));
}

#[test]
fn test_extract_common_factor_all_symbols() {
    let x = E::Symbol("x".to_string());
    let a = E::Symbol("a".to_string());
    let b = E::Symbol("b".to_string());

    // m = [[ax, bx], [x^2, x]]
    let data = vec![
        E::mul(vec![a.clone(), x.clone()]),
        E::mul(vec![b.clone(), x.clone()]),
        E::pow(x.clone(), E::int(2)),
        x.clone(),
    ];
    let m = Matrix::new(2, 2, data).unwrap();
    let (s, m_new) = extract_common_factor(&m);

    // Common factor should be x.
    assert_eq!(s, x);
    assert_eq!(m_new[(0, 0)], a);
    assert_eq!(m_new[(1, 0)], x);
    assert_eq!(m_new[(1, 1)], E::int(1));
}

#[test]
fn test_extract_common_factor_complex() {
    let det = E::Symbol("D".to_string());
    let inv_det = E::pow(det.clone(), E::int(-1));
    let a = E::Symbol("a".to_string());
    let b = E::Symbol("b".to_string());

    // m = [[a/D, b/D], [0, 1/D]]
    let data = vec![
        E::mul(vec![a.clone(), inv_det.clone()]),
        E::mul(vec![b.clone(), inv_det.clone()]),
        E::int(0),
        inv_det.clone(),
    ];
    let m = Matrix::new(2, 2, data).unwrap();
    let (s, m_new) = extract_common_factor(&m);

    // Common factor should be 1/D.
    assert_eq!(s, inv_det);
    assert_eq!(m_new[(0, 0)], a);
    assert_eq!(m_new[(0, 1)], b);
    assert_eq!(m_new[(1, 1)], E::int(1));
}

#[test]
fn test_extract_from_actual_inverse() {
    let a = E::Symbol("a".to_string());
    let b = E::Symbol("b".to_string());
    let c = E::Symbol("c".to_string());
    let d = E::Symbol("d".to_string());

    let m = Matrix::new(2, 2, vec![a.clone(), b.clone(), c.clone(), d.clone()]).unwrap();
    let inv = m.inverse_exact().unwrap().unwrap();

    let (s, m_factored) = extract_common_factor(&inv);

    // s should be 1 / (ad - bc) or similar
    println!("Factor: {}", s);
    println!("Matrix:\n{}", m_factored);

    // Verify that s * m_factored is the same as inv (each element)
    for r in 0..2 {
        for c in 0..2 {
            let original = &inv[(r, c)];
            let reconstructed = E::mul(vec![s.clone(), m_factored[(r, c)].clone()]).simplify();
            assert_eq!(
                original.clone().simplify(),
                reconstructed.simplify(),
                "Mismatch at ({}, {})",
                r,
                c
            );
        }
    }
}
