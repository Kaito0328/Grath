use super::*;

impl GaussianMixtureModel {
    fn new(
        weights: Vec<f64>,
        means: Vec<Vector<f64>>,
        covariances: Vec<Matrix<f64>>,
    ) -> StatisticsResult<Self> {
        if weights.is_empty() || means.is_empty() || covariances.is_empty() {
            return Err(StatisticsError::EmptyInput);
        }
        if means.len() != covariances.len() || means.len() != weights.len() {
            return Err(StatisticsError::InvalidParameter {
                what: "gmm dimensions",
                value: format!(
                    "weights={}, means={}, covariances={}",
                    weights.len(),
                    means.len(),
                    covariances.len()
                ),
            });
        }

        let sum_w = weights.iter().sum::<f64>();
        if !sum_w.is_finite() || sum_w <= 0.0 {
            return Err(StatisticsError::InvalidParameter {
                what: "gmm weights",
                value: "sum must be positive".to_string(),
            });
        }

        let normalized_weights = weights.into_iter().map(|w| w / sum_w).collect::<Vec<_>>();
        let distributions = means
            .into_iter()
            .zip(covariances.into_iter())
            .map(|(mean, cov)| {
                Self::new_gaussian_with_jitter(mean, cov).map_err(|e| {
                    StatisticsError::InvalidParameter {
                        what: "gmm covariance",
                        value: format!("{e}"),
                    }
                })
            })
            .collect::<StatisticsResult<Vec<_>>>()?;

        Ok(Self {
            weights: normalized_weights,
            distributions,
        })
    }

    fn new_gaussian_with_jitter(
        mean: Vector<f64>,
        cov: Matrix<f64>,
    ) -> StatisticsResult<MultivariateNormal> {
        let dim = cov.rows;
        let jitters = [0.0_f64, 1e-9, 1e-7, 1e-5, 1e-3];
        for jitter in jitters {
            let cov_try = if jitter == 0.0 {
                cov.clone()
            } else {
                &cov + &(&Matrix::identity(dim) * jitter)
            };
            if let Ok(dist) = MultivariateNormal::new(mean.clone(), cov_try) {
                return Ok(dist);
            }
        }
        Err(StatisticsError::DomainError {
            what: "gmm covariance",
            details: "matrix must be positive-definite",
        })
    }

    pub(super) fn fit(
        data: &[Vector<f64>],
        k: usize,
        max_iter: usize,
        tol: f64,
    ) -> StatisticsResult<Self> {
        let mut gmm = Self::init_params(data, k)?;
        let mut last_log_likelihood = f64::NEG_INFINITY;

        for _ in 0..max_iter {
            let responsibilities = gmm.expectation(data);
            gmm.maximization(&responsibilities, data)?;

            let log_likelihood = gmm.log_likelihood(data);
            if (log_likelihood - last_log_likelihood).abs() < tol {
                break;
            }
            last_log_likelihood = log_likelihood;
        }
        Ok(gmm)
    }

    fn init_params(data: &[Vector<f64>], k: usize) -> StatisticsResult<Self> {
        let n = data.len();
        if k == 0 || n < k {
            return Err(StatisticsError::InvalidParameter {
                what: "gmm k",
                value: format!("k must be in 1..=n, got k={}, n={}", k, n),
            });
        }

        let weights = vec![1.0 / k as f64; k];
        let mut means: Vec<Vector<f64>> = Vec::with_capacity(k);
        means.push(data[0].clone());
        while means.len() < k {
            let mut best_idx = 0usize;
            let mut best_score = f64::NEG_INFINITY;
            for (i, x) in data.iter().enumerate() {
                let mut min_d = f64::INFINITY;
                for m in &means {
                    let diff = x - m;
                    let d = diff.norm();
                    if d < min_d {
                        min_d = d;
                    }
                }
                if min_d > best_score {
                    best_score = min_d;
                    best_idx = i;
                }
            }
            means.push(data[best_idx].clone());
        }

        let dim = data[0].len();
        let covariances = vec![Matrix::identity(dim); k];
        Self::new(weights, means, covariances)
    }

    pub(super) fn log_pdf(&self, x: &Vector<f64>) -> f64 {
        let log_probs: Vec<f64> = self
            .weights
            .iter()
            .zip(self.distributions.iter())
            .map(|(w, dist)| w.ln() + dist.log_pdf(x))
            .collect();

        let max_log_prob = log_probs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        max_log_prob
            + log_probs
                .iter()
                .map(|lp| (lp - max_log_prob).exp())
                .sum::<f64>()
                .ln()
    }

    pub(super) fn log_likelihood(&self, data: &[Vector<f64>]) -> f64 {
        data.iter().map(|x| self.log_pdf(x)).sum()
    }

    pub(super) fn predict_proba(&self, x: &Vector<f64>) -> Vec<f64> {
        let likelihoods: Vec<f64> = self
            .weights
            .iter()
            .zip(self.distributions.iter())
            .map(|(w, dist)| w * dist.pdf(x))
            .collect();
        let total = likelihoods.iter().sum::<f64>();
        if !total.is_finite() || total <= 0.0 {
            let k = self.weights.len();
            return vec![1.0 / k as f64; k];
        }
        likelihoods.into_iter().map(|v| v / total).collect()
    }

    pub(super) fn predict(&self, x: &Vector<f64>) -> usize {
        self.predict_proba(x)
            .into_iter()
            .enumerate()
            .max_by(|(_, a), (_, b)| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
            .map(|(idx, _)| idx)
            .unwrap_or(0)
    }

    fn expectation(&self, data: &[Vector<f64>]) -> Vec<Vector<f64>> {
        data.iter()
            .map(|x| {
                let log_probs: Vec<f64> = self
                    .weights
                    .iter()
                    .zip(self.distributions.iter())
                    .map(|(w, dist)| w.ln() + dist.log_pdf(x))
                    .collect();

                let max_log_prob = log_probs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                let exps: Vec<f64> = log_probs
                    .iter()
                    .map(|lp| (lp - max_log_prob).exp())
                    .collect();
                let sum_exp = exps.iter().sum::<f64>();
                if !sum_exp.is_finite() || sum_exp <= 0.0 {
                    return Vector::new(vec![1.0 / self.weights.len() as f64; self.weights.len()]);
                }
                Vector::new(exps.into_iter().map(|v| v / sum_exp).collect())
            })
            .collect()
    }

    fn maximization(
        &mut self,
        responsibilities: &[Vector<f64>],
        data: &[Vector<f64>],
    ) -> StatisticsResult<()> {
        let n = data.len();
        let k = self.weights.len();
        let dim = data[0].len();
        let eps = 1e-12;

        let mut new_weights = Vec::with_capacity(k);
        let mut new_distributions = Vec::with_capacity(k);

        for j in 0..k {
            let resp_sum_raw = responsibilities.iter().map(|r| r[j]).sum::<f64>();
            let resp_sum = resp_sum_raw.max(eps);
            new_weights.push(resp_sum / n as f64);

            let new_mean = data
                .iter()
                .zip(responsibilities.iter())
                .fold(Vector::zeros(dim), |acc, (x_i, r_i)| acc + (x_i * r_i[j]))
                * (1.0 / resp_sum);

            let mut cov = data.iter().zip(responsibilities.iter()).fold(
                Matrix::zeros(dim, dim),
                |acc, (x_i, r_i)| {
                    let diff = x_i - &new_mean;
                    acc + (&(&diff * &diff.transpose()) * r_i[j])
                },
            ) * (1.0 / resp_sum);
            cov = &cov + &(&Matrix::identity(dim) * 1e-6);

            let dist = Self::new_gaussian_with_jitter(new_mean, cov)?;
            new_distributions.push(dist);
        }

        let sum_w = new_weights.iter().sum::<f64>().max(eps);
        self.weights = new_weights.into_iter().map(|w| w / sum_w).collect();
        self.distributions = new_distributions;
        Ok(())
    }
}
