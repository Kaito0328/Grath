use super::*;

pub fn run_gmm_fit(
    data: &[Vector<f64>],
    k: usize,
    max_iter: usize,
    tol: f64,
) -> StatisticsResult<GaussianMixtureFitResult> {
    if data.is_empty() {
        return Err(StatisticsError::EmptyInput);
    }
    if max_iter == 0 {
        return Err(StatisticsError::InvalidParameter {
            what: "gmm max_iter",
            value: "must be > 0".to_string(),
        });
    }
    if !tol.is_finite() || tol <= 0.0 {
        return Err(StatisticsError::InvalidParameter {
            what: "gmm tol",
            value: format!("must be positive finite, got {}", tol),
        });
    }

    let gmm = GaussianMixtureModel::fit(data, k, max_iter, tol)?;
    let means = gmm
        .distributions
        .iter()
        .map(|d| d.mean().as_slice().to_vec())
        .collect::<Vec<_>>();
    let covariance_diagonals = gmm
        .distributions
        .iter()
        .map(|d| matrix_diag(&d.covariance()))
        .collect::<Vec<_>>();
    let assignments = data.iter().map(|x| gmm.predict(x)).collect::<Vec<_>>();
    let log_likelihood = gmm.log_likelihood(data);

    Ok(GaussianMixtureFitResult {
        weights: gmm.weights.clone(),
        means,
        covariance_diagonals,
        assignments,
        log_likelihood,
    })
}

pub fn run_gmm_pdf(
    data: &[Vector<f64>],
    x: &Vector<f64>,
    k: usize,
    max_iter: usize,
    tol: f64,
) -> StatisticsResult<f64> {
    let gmm = GaussianMixtureModel::fit(data, k, max_iter, tol)?;
    Ok(gmm.log_pdf(x).exp())
}

pub fn run_gmm_log_pdf(
    data: &[Vector<f64>],
    x: &Vector<f64>,
    k: usize,
    max_iter: usize,
    tol: f64,
) -> StatisticsResult<f64> {
    let gmm = GaussianMixtureModel::fit(data, k, max_iter, tol)?;
    Ok(gmm.log_pdf(x))
}

pub fn run_gmm_predict_proba(
    data: &[Vector<f64>],
    x: &Vector<f64>,
    k: usize,
    max_iter: usize,
    tol: f64,
) -> StatisticsResult<Vec<f64>> {
    let gmm = GaussianMixtureModel::fit(data, k, max_iter, tol)?;
    Ok(gmm.predict_proba(x))
}

pub fn run_gmm_predict(
    data: &[Vector<f64>],
    x: &Vector<f64>,
    k: usize,
    max_iter: usize,
    tol: f64,
) -> StatisticsResult<usize> {
    let gmm = GaussianMixtureModel::fit(data, k, max_iter, tol)?;
    Ok(gmm.predict(x))
}
