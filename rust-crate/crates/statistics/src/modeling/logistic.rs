use super::*;

fn sigmoid(z: f64) -> f64 {
    if z >= 0.0 {
        1.0 / (1.0 + (-z).exp())
    } else {
        let ez = z.exp();
        ez / (1.0 + ez)
    }
}

fn logistic_predict_proba_design_row(
    coefficients: &Vector<f64>,
    x_design_row: &Vector<f64>,
) -> StatisticsResult<f64> {
    if coefficients.len() != x_design_row.len() {
        return Err(StatisticsError::InvalidParameter {
            what: "logistic design row",
            value: format!(
                "expected {} coefficients for design row, got {}",
                x_design_row.len(),
                coefficients.len()
            ),
        });
    }

    Ok(sigmoid(coefficients.dot(x_design_row)))
}

pub fn logistic_predict_proba(
    coefficients: &Vector<f64>,
    x: &Vector<f64>,
) -> StatisticsResult<f64> {
    if coefficients.len() != x.len() + 1 {
        return Err(StatisticsError::InvalidParameter {
            what: "logistic coefficients",
            value: format!(
                "expected {} coefficients (including intercept), got {}",
                x.len() + 1,
                coefficients.len()
            ),
        });
    }

    let intercept = coefficients[0];
    let linear = (0..x.len())
        .map(|idx| coefficients[idx + 1] * x[idx])
        .sum::<f64>();
    Ok(sigmoid(intercept + linear))
}

pub fn logistic_predict(coefficients: &Vector<f64>, x: &Vector<f64>) -> StatisticsResult<f64> {
    Ok(if logistic_predict_proba(coefficients, x)? >= 0.5 {
        1.0
    } else {
        0.0
    })
}

pub fn logistic_regression(
    x_input: &Matrix<f64>,
    y: &Vector<f64>,
    alpha: f64,
    max_iter: usize,
) -> StatisticsResult<LogisticRegressionResult> {
    if x_input.rows == 0 || x_input.cols == 0 || y.is_empty() {
        return Err(StatisticsError::EmptyInput);
    }
    if x_input.rows != y.len() {
        return Err(StatisticsError::InvalidParameter {
            what: "logistic data",
            value: format!("x rows {} != y len {}", x_input.rows, y.len()),
        });
    }
    if !(alpha.is_finite() && alpha > 0.0) {
        return Err(StatisticsError::InvalidParameter {
            what: "alpha",
            value: format!("must be positive finite, got {}", alpha),
        });
    }
    if max_iter == 0 {
        return Err(StatisticsError::InvalidParameter {
            what: "max_iter",
            value: "must be > 0".to_string(),
        });
    }
    if let Some((idx, value)) = y
        .iter()
        .enumerate()
        .find(|(_, value)| (**value - 0.0).abs() > 1e-12 && (**value - 1.0).abs() > 1e-12)
    {
        return Err(StatisticsError::InvalidParameter {
            what: "y",
            value: format!("label at index {} must be 0 or 1, got {}", idx, value),
        });
    }

    let ones = Matrix::new(x_input.rows, 1, vec![1.0; x_input.rows]).map_err(|e| {
        StatisticsError::InvalidParameter {
            what: "logistic intercept",
            value: e.to_string(),
        }
    })?;
    let x = ones
        .hstack(x_input)
        .map_err(|e| StatisticsError::InvalidParameter {
            what: "logistic design matrix",
            value: e.to_string(),
        })?;

    let mut beta = Vector::zeros(x.cols);
    for _ in 0..max_iter {
        let probs: Vec<f64> = (0..x.rows)
            .map(|i| {
                let row = x.row(i).map_err(|e| StatisticsError::InvalidParameter {
                    what: "logistic row",
                    value: e.to_string(),
                })?;
                logistic_predict_proba_design_row(&beta, &row)
            })
            .collect::<StatisticsResult<Vec<_>>>()?;

        let p = Vector::new(probs);
        let error = y - &p;
        let gradient = &x.transpose() * &error;
        beta = beta + &(&gradient * alpha);
    }

    let probabilities: Vec<f64> = (0..x.rows)
        .map(|i| {
            let row = x.row(i).map_err(|e| StatisticsError::InvalidParameter {
                what: "logistic row",
                value: e.to_string(),
            })?;
            logistic_predict_proba_design_row(&beta, &row)
        })
        .collect::<StatisticsResult<Vec<_>>>()?;
    let predictions = probabilities
        .iter()
        .map(|p| if *p >= 0.5 { 1.0 } else { 0.0 })
        .collect::<Vec<_>>();

    Ok(LogisticRegressionResult {
        coefficients: beta.into_iter().collect(),
        probabilities,
        predictions,
    })
}
