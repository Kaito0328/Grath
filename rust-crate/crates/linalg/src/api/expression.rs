use super::{format_matrix, parse_matrix, Matrix};
pub(super) fn evaluate_expression(
    expression: String,
    definitions: String,
) -> std::result::Result<String, String> {
    use algebraic::expr::{finite, Evaluator};
    #[derive(Clone)]
    enum Value {
        Scalar(f64),
        Mat(Matrix<f64>),
    }
    use Value::*;
    fn scale(mut a: Matrix<f64>, k: f64) -> Value {
        for v in &mut a.data {
            *v *= k;
        }
        Mat(a)
    }
    let mut e = Evaluator {
        literal: |s| finite(s).map(Scalar),
        variables: Default::default(),
        functions: Default::default(),
        binary: |op, a, b| match (op, a, b) {
            (op, Scalar(x), Scalar(y)) => {
                (algebraic::expr::scalar_evaluator().binary)(op, x, y).map(Scalar)
            }
            ('*', Scalar(k), Mat(m)) | ('*', Mat(m), Scalar(k)) => Ok(scale(m, k)),
            ('/', Mat(m), Scalar(k)) if k != 0. => Ok(scale(m, 1. / k)),
            ('^', Mat(m), Scalar(k)) if m.rows == m.cols && k.fract() == 0. && k.abs() <= 1024. => {
                let mut base = if k < 0. {
                    m.inverse().ok_or("Singular matrix")?
                } else {
                    m
                };
                let mut out = Matrix::identity(base.rows);
                let mut n = k.abs() as usize;
                while n > 0 {
                    if n % 2 == 1 {
                        out = &out * &base;
                    }
                    n /= 2;
                    if n > 0 {
                        base = &base * &base;
                    }
                }
                Ok(Mat(out))
            }
            (op, Mat(a), Mat(b)) => match op {
                '+' => a.checked_add(&b),
                '-' => a.checked_sub(&b),
                '*' => a.checked_mul(&b),
                _ => return Err("Invalid matrix operator".into()),
            }
            .map(Mat)
            .map_err(|e| e.to_string()),
            _ => Err("Invalid operand or exponent".into()),
        },
    };
    e.define(&definitions, |s| {
        parse_matrix::<f64>(s).map(Mat).map_err(|e| e.to_string())
    })?;
    for name in ["inv", "det", "transpose", "trace"] {
        e.functions.insert(
            name.into(),
            Box::new(move |args| match args {
                [Mat(m)] if name == "transpose" => Ok(Mat(m.transpose())),
                [Mat(m)] if m.rows == m.cols => match name {
                    "inv" => m.inverse().map(Mat).ok_or_else(|| "Singular matrix".into()),
                    "det" => m.determinant().map(Scalar).map_err(|e| e.to_string()),
                    _ => Ok(Scalar((0..m.rows).map(|i| m[(i, i)]).sum())),
                },
                _ => Err(format!("Invalid argument to {name}")),
            }),
        );
    }
    Ok(match e.evaluate(&expression)? {
        Scalar(x) => x.to_string(),
        Mat(m) => format_matrix(&m),
    })
}
