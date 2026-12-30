use super::*;

fn stabilize_precision(p: &Matrix<f64>, min_diag: f64) -> Matrix<f64> {
    let mut out = p.clone();
    let n = std::cmp::min(out.rows, out.cols);
    for i in 0..n {
        if out[(i, i)] < min_diag {
            out[(i, i)] = min_diag;
        }
    }
    out
}

fn stabilize_covariance(c: &Matrix<f64>, min_diag: f64) -> Matrix<f64> {
    let sym = (c + &c.transpose()) * 0.5;
    let mut out = sym.clone();
    let n = std::cmp::min(out.rows, out.cols);
    for i in 0..n {
        if out[(i, i)] < min_diag {
            out[(i, i)] = min_diag;
        }
    }
    out
}

fn frobenius_norm(m: &Matrix<f64>) -> f64 {
    let mut s = 0.0;
    for i in 0..m.rows {
        for j in 0..m.cols {
            let v = m[(i, j)];
            s += v * v;
        }
    }
    s.sqrt()
}

pub fn run_bayesian_em(
    y: &Vector<f64>,
    h: &Matrix<f64>,
    max_iter: usize,
    tol: f64,
) -> StatisticsResult<BayesianEmResult> {
    if y.is_empty() || h.rows == 0 || h.cols == 0 {
        return Err(StatisticsError::EmptyInput);
    }
    if y.len() != h.rows {
        return Err(StatisticsError::InvalidParameter {
            what: "bayesian em y/h shape",
            value: format!("y len {} != h rows {}", y.len(), h.rows),
        });
    }
    if max_iter == 0 {
        return Err(StatisticsError::InvalidParameter {
            what: "bayesian em max_iter",
            value: "must be > 0".to_string(),
        });
    }
    if !tol.is_finite() || tol <= 0.0 {
        return Err(StatisticsError::InvalidParameter {
            what: "bayesian em tol",
            value: format!("must be positive finite, got {}", tol),
        });
    }

    let mut prior_mean = Vector::zeros(h.cols);
    let mut prior_precision = Matrix::identity(h.cols) * 0.01;
    let mut noise_cov = Matrix::identity(h.rows) * 0.01;

    for _ in 0..max_iter {
        let stabilized_prior_precision = stabilize_precision(&prior_precision, 1e-8);
        let (posterior_mean, posterior_precision) = bayesian_estimation_with_precision_core(
            y,
            h,
            &prior_mean,
            &stabilized_prior_precision,
            &noise_cov,
        )?;

        let new_prior_mean = posterior_mean.clone();
        let new_prior_precision = posterior_precision.clone();

        let diff = y - &(h * &posterior_mean);
        let ht = h.transpose();
        let pn_ht = posterior_precision.solve_matrix(&ht).map_err(|e| {
            StatisticsError::InvalidParameter {
                what: "bayesian em precision solve_matrix",
                value: e.to_string(),
            }
        })?;

        let raw_noise_cov = (&diff * &diff.transpose() + h * &pn_ht) * (1.0 / y.len() as f64);
        let new_noise_cov = stabilize_covariance(&raw_noise_cov, 1e-8);

        let delta_mean = (&new_prior_mean - &prior_mean).norm();
        let delta_prec = frobenius_norm(&(&new_prior_precision - &prior_precision));
        let delta_noise = frobenius_norm(&(&new_noise_cov - &noise_cov));

        prior_mean = new_prior_mean;
        prior_precision = new_prior_precision;
        noise_cov = new_noise_cov;

        if delta_mean < tol && delta_prec < tol && delta_noise < tol {
            break;
        }
    }

    let prior_covariance = prior_precision
        .inverse()
        .ok_or(StatisticsError::InvalidParameter {
            what: "bayesian em prior precision",
            value: "matrix is not invertible".to_string(),
        })?;

    Ok(BayesianEmResult {
        prior_mean: prior_mean.as_slice().to_vec(),
        prior_covariance: matrix_to_rows(&prior_covariance),
        noise_covariance: matrix_to_rows(&noise_cov),
    })
}
