use crate::distribution::multivariate_continuous::{
    core::MultivariateDistribution, normal::MultivariateNormal,
};
use crate::{Result as StatisticsResult, StatisticsError};
use linalg::matrix::numerical::{Pseudoinverse, SvdDeComposition};
use linalg::{Matrix, Result as LinalgResult, Vector};

pub struct RegressionResult {
    pub coefficients: Vec<f64>,
    pub r_squared: f64,
    pub residuals: Vec<f64>,
}

pub struct LogisticRegressionResult {
    pub coefficients: Vec<f64>,
    pub probabilities: Vec<f64>,
    pub predictions: Vec<f64>,
}

pub struct KalmanFilterRunResult {
    pub states: Vec<Vec<f64>>,
    pub covariance_diagonals: Vec<Vec<f64>>,
}

pub struct GaussianMixtureFitResult {
    pub weights: Vec<f64>,
    pub means: Vec<Vec<f64>>,
    pub covariance_diagonals: Vec<Vec<f64>>,
    pub assignments: Vec<usize>,
    pub log_likelihood: f64,
}

pub struct RegularizedRegressionResult {
    pub coefficients: Vec<f64>,
    pub residuals: Vec<f64>,
}

pub struct BayesianPosteriorResult {
    pub posterior_mean: Vec<f64>,
    pub posterior_covariance: Vec<Vec<f64>>,
}

pub struct BayesianEmResult {
    pub prior_mean: Vec<f64>,
    pub prior_covariance: Vec<Vec<f64>>,
    pub noise_covariance: Vec<Vec<f64>>,
}

struct GaussianMixtureModel {
    weights: Vec<f64>,
    distributions: Vec<MultivariateNormal>,
}

pub struct KalmanFilter {
    x: Vector<f64>,
    p: Matrix<f64>,
    f: Matrix<f64>,
    h: Matrix<f64>,
    q: Matrix<f64>,
    r: Matrix<f64>,
}

pub(crate) fn matrix_to_rows(m: &Matrix<f64>) -> Vec<Vec<f64>> {
    (0..m.rows)
        .map(|r| (0..m.cols).map(|c| m[(r, c)]).collect::<Vec<_>>())
        .collect::<Vec<_>>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logistic_regression_learns_simple_separable_data() {
        let x = Matrix::new(4, 1, vec![0.0, 1.0, 2.0, 3.0]).unwrap();
        let y = Vector::new(vec![0.0, 0.0, 1.0, 1.0]);

        let result = logistic_regression(&x, &y, 0.1, 5000).unwrap();

        assert_eq!(result.predictions, vec![0.0, 0.0, 1.0, 1.0]);
        assert!(result.probabilities[0] < 0.5);
        assert!(result.probabilities[3] > 0.5);
        assert_eq!(result.coefficients.len(), 2);
    }

    #[test]
    fn kalman_filter_tracks_1d_position() {
        let initial_x = Vector::new(vec![0.0, 1.0]);
        let initial_p = Matrix::identity(2);
        let f = Matrix::new(2, 2, vec![1.0, 1.0, 0.0, 1.0]).unwrap();
        let h = Matrix::new(1, 2, vec![1.0, 0.0]).unwrap();
        let q = Matrix::new(2, 2, vec![1e-3, 0.0, 0.0, 1e-3]).unwrap();
        let r = Matrix::new(1, 1, vec![0.1]).unwrap();
        let observations = vec![
            Vector::new(vec![1.0]),
            Vector::new(vec![2.0]),
            Vector::new(vec![3.0]),
        ];

        let out = run_kalman_filter(initial_x, initial_p, f, h, q, r, &observations).unwrap();
        assert_eq!(out.states.len(), 3);
        assert_eq!(out.covariance_diagonals.len(), 3);
        let last = out.states.last().unwrap();
        assert!((last[0] - 3.0).abs() < 0.2);
    }

    #[test]
    fn gmm_fit_separates_two_1d_clusters() {
        let data = vec![
            Vector::new(vec![-0.1]),
            Vector::new(vec![0.0]),
            Vector::new(vec![0.2]),
            Vector::new(vec![9.8]),
            Vector::new(vec![10.0]),
            Vector::new(vec![10.2]),
        ];

        let out = run_gmm_fit(&data, 2, 100, 1e-6).unwrap();
        assert_eq!(out.weights.len(), 2);
        assert_eq!(out.means.len(), 2);
        assert_eq!(out.assignments.len(), data.len());
        // Means should be separated enough for two obvious clusters.
        let mut m = out.means.iter().map(|v| v[0]).collect::<Vec<_>>();
        m.sort_by(|a, b| a.partial_cmp(b).unwrap());
        assert!(m[1] - m[0] > 5.0);
    }

    #[test]
    fn ridge_regression_fits_simple_line() {
        let a = Matrix::new(4, 2, vec![1.0, 0.0, 1.0, 1.0, 1.0, 2.0, 1.0, 3.0]).unwrap();
        let b = Vector::new(vec![1.0, 3.0, 5.0, 7.0]);

        let out = ridge_regression(&a, &b, 1e-6).unwrap();
        assert_eq!(out.coefficients.len(), 2);
        assert!(out.coefficients[1] > 1.5);
    }

    #[test]
    fn bayesian_em_runs_on_small_system() {
        let y = Vector::new(vec![1.0, 2.0, 3.0]);
        let h = Matrix::new(3, 2, vec![1.0, 0.0, 1.0, 1.0, 1.0, 2.0]).unwrap();

        let out = run_bayesian_em(&y, &h, 50, 1e-6).unwrap();
        assert_eq!(out.prior_mean.len(), 2);
        assert_eq!(out.prior_covariance.len(), 2);
        assert_eq!(out.noise_covariance.len(), 3);
    }

    #[test]
    fn ols_solver_matches_simple_system() {
        let a = Matrix::new(3, 2, vec![1.0, 0.0, 1.0, 1.0, 1.0, 2.0]).unwrap();
        let b = Vector::new(vec![1.0, 2.0, 3.0]);

        let out = solve_linear_system_ols(&a, &b).unwrap();
        assert_eq!(out.coefficients.len(), 2);
        assert!(out.coefficients[0].is_finite());
        assert!(out.coefficients[1].is_finite());
    }
}

mod linear;
pub use linear::*;
mod bayesian;
pub use bayesian::*;
mod expectation_maximization;
pub use expectation_maximization::*;
mod logistic;
pub use logistic::*;
mod kalman;
pub use kalman::*;
mod mixture;
mod mixture_queries;
pub use mixture_queries::*;
