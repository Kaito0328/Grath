use super::*;

#[test]
fn parses_reference_to_generic_path() {
    let ty = RustType::parse_str("& Matrix < Rational >");
    assert_eq!(ty.canonical(), "&Matrix<Rational>");
    assert_eq!(ty.without_reference().base_ident(), Some("Matrix"));
}

#[test]
fn parses_result_vec_with_error() {
    let ty = RustType::parse_str("std::result::Result < Vec < f64 >, LinalgError >");
    assert_eq!(ty.canonical(), "Result<Vec<f64>, LinalgError>");
    match ty {
        RustType::Result { ok, err } => {
            assert_eq!(ok.canonical(), "Vec<f64>");
            assert_eq!(err.expect("err").canonical(), "LinalgError");
        }
        _ => panic!("expected result"),
    }
}

#[test]
fn parses_arg_definition() {
    let (name, ty) = parse_arg_type("mut a: &mut Matrix<Rational>").expect("arg");
    assert_eq!(name, "a");
    assert!(ty.is_mut_reference());
    assert_eq!(ty.without_reference().canonical(), "Matrix<Rational>");
}
