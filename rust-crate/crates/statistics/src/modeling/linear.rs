use super::*;

/// Perform simple linear regression y = b0 + b1*x
pub fn simple_linear_regression(x: &[f64], y: &[f64]) -> LinalgResult<RegressionResult> {
    if x.len() != y.len() || x.is_empty() {
        return Err(linalg::LinalgError::DimensionMismatch {
            expected: "X and Y must have the same non-zero length".into(),
            found: format!("len(x)={}, len(y)={}", x.len(), y.len()),
        });
    }

    let n = x.len();
    let mut a = Matrix::zeros(n, 2);
    for i in 0..n {
        a[(i, 0)] = 1.0;
        a[(i, 1)] = x[i];
    }
    let b = Vector::new(y.to_vec());

    let a_pinv = a.pinv()?;
    let coeffs = &a_pinv * &b;

    // R^2 calculation
    let y_mean = y.iter().sum::<f64>() / n as f64;
    let ss_tot: f64 = y.iter().map(|v| (v - y_mean).powi(2)).sum();

    let mut y_pred = Vec::with_capacity(n);
    for x_i in x.iter().take(n) {
        y_pred.push(coeffs[0] + coeffs[1] * *x_i);
    }

    let mut residuals = Vec::with_capacity(n);
    for i in 0..n {
        residuals.push(y[i] - y_pred[i]);
    }

    let ss_res: f64 = residuals.iter().map(|v| v.powi(2)).sum();

    let r_squared = 1.0 - (ss_res / ss_tot);

    Ok(RegressionResult {
        coefficients: coeffs.into_iter().collect(),
        r_squared,
        residuals,
    })
}

pub fn solve_linear_system_ols(
    a: &Matrix<f64>,
    b: &Vector<f64>,
) -> StatisticsResult<RegularizedRegressionResult> {
    if a.rows == 0 || a.cols == 0 || b.is_empty() {
        return Err(StatisticsError::EmptyInput);
    }
    if a.rows != b.len() {
        return Err(StatisticsError::InvalidParameter {
            what: "ols data",
            value: format!("a rows {} != b len {}", a.rows, b.len()),
        });
    }

    let a_pinv = a.pinv().map_err(|e| StatisticsError::InvalidParameter {
        what: "ols pseudoinverse",
        value: e.to_string(),
    })?;
    let x = &a_pinv * b;
    let residuals = b - &(a * &x);

    Ok(RegularizedRegressionResult {
        coefficients: x.as_slice().to_vec(),
        residuals: residuals.as_slice().to_vec(),
    })
}

pub fn ridge_regression(
    a: &Matrix<f64>,
    b: &Vector<f64>,
    alpha: f64,
) -> StatisticsResult<RegularizedRegressionResult> {
    if a.rows == 0 || a.cols == 0 || b.is_empty() {
        return Err(StatisticsError::EmptyInput);
    }
    if a.rows != b.len() {
        return Err(StatisticsError::InvalidParameter {
            what: "ridge data",
            value: format!("a rows {} != b len {}", a.rows, b.len()),
        });
    }
    if !alpha.is_finite() || alpha < 0.0 {
        return Err(StatisticsError::InvalidParameter {
            what: "ridge alpha",
            value: format!("must be non-negative finite, got {}", alpha),
        });
    }

    let svd = a.svd().map_err(|e| StatisticsError::InvalidParameter {
        what: "ridge svd",
        value: e.to_string(),
    })?;
    let ut_b = &svd.u.transpose() * b;

    let mut d_ut_b = Vector::zeros(svd.sigma.len());
    let alpha_sq = alpha * alpha;
    for i in 0..svd.sigma.len() {
        let s = svd.sigma[i];
        d_ut_b[i] = (s / (s * s + alpha_sq)) * ut_b[i];
    }

    let coeff = &svd.v * &d_ut_b;
    let residuals = b - &(a * &coeff);

    Ok(RegularizedRegressionResult {
        coefficients: coeff.as_slice().to_vec(),
        residuals: residuals.as_slice().to_vec(),
    })
}

pub fn lasso_soft_thresholding(z: f64, gamma: f64) -> f64 {
    if z > gamma {
        z - gamma
    } else if z < -gamma {
        z + gamma
    } else {
        0.0
    }
}

pub fn lasso_regression(
    a: &Matrix<f64>,
    b: &Vector<f64>,
    alpha: f64,
    max_iter: usize,
    tol: f64,
) -> StatisticsResult<RegularizedRegressionResult> {
    if a.rows == 0 || a.cols == 0 || b.is_empty() {
        return Err(StatisticsError::EmptyInput);
    }
    if a.rows != b.len() {
        return Err(StatisticsError::InvalidParameter {
            what: "lasso data",
            value: format!("a rows {} != b len {}", a.rows, b.len()),
        });
    }
    if !alpha.is_finite() || alpha < 0.0 {
        return Err(StatisticsError::InvalidParameter {
            what: "lasso alpha",
            value: format!("must be non-negative finite, got {}", alpha),
        });
    }
    if max_iter == 0 {
        return Err(StatisticsError::InvalidParameter {
            what: "lasso max_iter",
            value: "must be > 0".to_string(),
        });
    }
    if !tol.is_finite() || tol <= 0.0 {
        return Err(StatisticsError::InvalidParameter {
            what: "lasso tol",
            value: format!("must be positive finite, got {}", tol),
        });
    }

    let d = a.cols;
    let mut a_col_norm_sq = Vec::with_capacity(d);
    for j in 0..d {
        let col = a.col(j).map_err(|e| StatisticsError::InvalidParameter {
            what: "lasso column",
            value: e.to_string(),
        })?;
        a_col_norm_sq.push(col.dot(&col));
    }

    let mut x = Vector::zeros(d);
    for _ in 0..max_iter {
        let mut max_delta = 0.0;

        for j in 0..d {
            let old_xj = x[j];

            let mut r = b.clone();
            for k in 0..d {
                if k != j {
                    let col_k = a.col(k).map_err(|e| StatisticsError::InvalidParameter {
                        what: "lasso column",
                        value: e.to_string(),
                    })?;
                    r = &r - &(&col_k * x[k]);
                }
            }

            let col_j = a.col(j).map_err(|e| StatisticsError::InvalidParameter {
                what: "lasso column",
                value: e.to_string(),
            })?;
            let rho = col_j.dot(&r);

            if a_col_norm_sq[j] > 1e-12 {
                x[j] = lasso_soft_thresholding(rho, alpha) / a_col_norm_sq[j];
            } else {
                x[j] = 0.0;
            }

            let delta = (x[j] - old_xj).abs();
            if delta > max_delta {
                max_delta = delta;
            }
        }

        if max_delta < tol {
            break;
        }
    }

    let residuals = b - &(a * &x);
    Ok(RegularizedRegressionResult {
        coefficients: x.as_slice().to_vec(),
        residuals: residuals.as_slice().to_vec(),
    })
}
