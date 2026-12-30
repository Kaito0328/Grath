use super::*;

pub(super) fn bayesian_estimation_with_precision_core(
    y: &Vector<f64>,
    h: &Matrix<f64>,
    prior_mean: &Vector<f64>,
    prior_precision: &Matrix<f64>,
    noise_cov: &Matrix<f64>,
) -> StatisticsResult<(Vector<f64>, Matrix<f64>)> {
    let ht = h.transpose();
    let noise_cov_lu = match noise_cov.lu_decompose() {
        Ok(lu) => lu,
        Err(_) => {
            let jitter = Matrix::identity(noise_cov.rows) * 1e-8;
            let adjusted = noise_cov + &jitter;
            adjusted
                .lu_decompose()
                .map_err(|e| StatisticsError::InvalidParameter {
                    what: "bayesian noise covariance",
                    value: e.to_string(),
                })?
        }
    };

    let z =
        Matrix::solve_with_lu(&noise_cov_lu, y).map_err(|e| StatisticsError::InvalidParameter {
            what: "bayesian solve z",
            value: e.to_string(),
        })?;
    let w = Matrix::solve_matrix_with_lu(&noise_cov_lu, h).map_err(|e| {
        StatisticsError::InvalidParameter {
            what: "bayesian solve w",
            value: e.to_string(),
        }
    })?;

    let q = prior_precision * prior_mean;
    let posterior_precision = &ht * &w + prior_precision;
    let ht_z: Vector<f64> = &ht * &z;
    let rhs: Vector<f64> = &ht_z + &q;
    let posterior_mean =
        posterior_precision
            .solve(&rhs)
            .map_err(|e| StatisticsError::InvalidParameter {
                what: "bayesian posterior solve",
                value: e.to_string(),
            })?;

    Ok((posterior_mean, posterior_precision))
}

pub fn bayesian_estimation_with_precision(
    y: &Vector<f64>,
    h: &Matrix<f64>,
    prior_mean: &Vector<f64>,
    prior_precision: &Matrix<f64>,
    noise_cov: &Matrix<f64>,
) -> StatisticsResult<BayesianPosteriorResult> {
    if y.is_empty() || h.rows == 0 || h.cols == 0 {
        return Err(StatisticsError::EmptyInput);
    }
    if y.len() != h.rows {
        return Err(StatisticsError::InvalidParameter {
            what: "bayesian precision y/h shape",
            value: format!("y len {} != h rows {}", y.len(), h.rows),
        });
    }
    if prior_mean.len() != h.cols {
        return Err(StatisticsError::InvalidParameter {
            what: "bayesian precision prior mean",
            value: format!("prior_mean len {} != h cols {}", prior_mean.len(), h.cols),
        });
    }
    if prior_precision.rows != h.cols || prior_precision.cols != h.cols {
        return Err(StatisticsError::InvalidParameter {
            what: "bayesian precision matrix",
            value: format!(
                "expected {}x{}, got {}x{}",
                h.cols, h.cols, prior_precision.rows, prior_precision.cols
            ),
        });
    }
    if noise_cov.rows != h.rows || noise_cov.cols != h.rows {
        return Err(StatisticsError::InvalidParameter {
            what: "bayesian noise covariance",
            value: format!(
                "expected {}x{}, got {}x{}",
                h.rows, h.rows, noise_cov.rows, noise_cov.cols
            ),
        });
    }

    let (posterior_mean, posterior_precision) =
        bayesian_estimation_with_precision_core(y, h, prior_mean, prior_precision, noise_cov)?;

    let posterior_covariance =
        posterior_precision
            .inverse()
            .ok_or(StatisticsError::InvalidParameter {
                what: "bayesian posterior precision",
                value: "matrix is not invertible".to_string(),
            })?;

    Ok(BayesianPosteriorResult {
        posterior_mean: posterior_mean.as_slice().to_vec(),
        posterior_covariance: matrix_to_rows(&posterior_covariance),
    })
}

pub fn bayesian_estimation(
    y: &Vector<f64>,
    h: &Matrix<f64>,
    prior_mean: &Vector<f64>,
    prior_cov: &Matrix<f64>,
    noise_cov: &Matrix<f64>,
) -> StatisticsResult<BayesianPosteriorResult> {
    if y.is_empty() || h.rows == 0 || h.cols == 0 {
        return Err(StatisticsError::EmptyInput);
    }
    if y.len() != h.rows {
        return Err(StatisticsError::InvalidParameter {
            what: "bayesian y/h shape",
            value: format!("y len {} != h rows {}", y.len(), h.rows),
        });
    }
    if prior_mean.len() != h.cols {
        return Err(StatisticsError::InvalidParameter {
            what: "bayesian prior mean",
            value: format!("prior_mean len {} != h cols {}", prior_mean.len(), h.cols),
        });
    }
    if prior_cov.rows != h.cols || prior_cov.cols != h.cols {
        return Err(StatisticsError::InvalidParameter {
            what: "bayesian prior covariance",
            value: format!(
                "expected {}x{}, got {}x{}",
                h.cols, h.cols, prior_cov.rows, prior_cov.cols
            ),
        });
    }
    if noise_cov.rows != h.rows || noise_cov.cols != h.rows {
        return Err(StatisticsError::InvalidParameter {
            what: "bayesian noise covariance",
            value: format!(
                "expected {}x{}, got {}x{}",
                h.rows, h.rows, noise_cov.rows, noise_cov.cols
            ),
        });
    }

    let prior_precision = prior_cov
        .inverse()
        .ok_or(StatisticsError::InvalidParameter {
            what: "bayesian prior covariance",
            value: "matrix is not invertible".to_string(),
        })?;

    let (posterior_mean, posterior_precision) =
        bayesian_estimation_with_precision_core(y, h, prior_mean, &prior_precision, noise_cov)?;

    let posterior_covariance =
        posterior_precision
            .inverse()
            .ok_or(StatisticsError::InvalidParameter {
                what: "bayesian posterior precision",
                value: "matrix is not invertible".to_string(),
            })?;

    Ok(BayesianPosteriorResult {
        posterior_mean: posterior_mean.as_slice().to_vec(),
        posterior_covariance: matrix_to_rows(&posterior_covariance),
    })
}
