use super::*;

#[derive(Debug, Serialize, serde::Deserialize)]
pub struct DescriptiveStatsDto {
    pub mean: f64,
    pub median: f64,
    pub variance: f64,
    pub std_dev: f64,
    pub skewness: f64,
    pub kurtosis: f64,
    pub range: f64,
    pub q1: f64,
    pub q3: f64,
    pub iqr: f64,
    pub n: usize,
}

#[derive(Debug, Serialize, serde::Deserialize)]
pub struct TestResultDto {
    pub stat: f64,
    pub p_value: f64,
    pub df1: f64,
    pub df2: f64,
    pub ci_lower: f64,
    pub ci_upper: f64,
    pub effect: f64,
    pub n1: usize,
    pub n2: usize,
    pub method: String,
    pub tail: String,
}

#[derive(Debug, Serialize, serde::Deserialize)]
pub struct RegressionResultDto {
    pub intercept: f64,
    pub slope: f64,
    pub r_squared: f64,
    pub coefficients: Vec<f64>,
    pub residuals: Vec<f64>,
}

#[derive(Debug, Serialize, serde::Deserialize)]
pub struct LogisticRegressionDto {
    pub coefficients: Vec<f64>,
    pub probabilities: Vec<f64>,
    pub predictions: Vec<f64>,
}

#[derive(Debug, Serialize, serde::Deserialize)]
pub struct KalmanFilterRunDto {
    pub states: Vec<Vec<f64>>,
    pub covariance_diagonals: Vec<Vec<f64>>,
}

#[derive(Debug, Serialize, serde::Deserialize)]
pub struct GaussianMixtureFitDto {
    pub weights: Vec<f64>,
    pub means: Vec<Vec<f64>>,
    pub covariance_diagonals: Vec<Vec<f64>>,
    pub assignments: Vec<usize>,
    pub log_likelihood: f64,
}

#[derive(Debug, Serialize, serde::Deserialize)]
pub struct RegularizedRegressionDto {
    pub coefficients: Vec<f64>,
    pub residuals: Vec<f64>,
}

#[derive(Debug, Serialize, serde::Deserialize)]
pub struct BayesianPosteriorDto {
    pub posterior_mean: Vec<f64>,
    pub posterior_covariance: Vec<Vec<f64>>,
}

#[derive(Debug, Serialize, serde::Deserialize)]
pub struct BayesianEmDto {
    pub prior_mean: Vec<f64>,
    pub prior_covariance: Vec<Vec<f64>>,
    pub noise_covariance: Vec<Vec<f64>>,
}

impl From<TestResult> for TestResultDto {
    fn from(r: TestResult) -> Self {
        let tail_str = match r.tail {
            Tail::TwoSided => "two-sided",
            Tail::Less => "less",
            Tail::Greater => "greater",
        };
        let (ci_lower, ci_upper) = r.ci.unwrap_or((f64::NAN, f64::NAN));
        TestResultDto {
            stat: r.stat,
            p_value: r.p_value,
            df1: r.df1.unwrap_or(f64::NAN),
            df2: r.df2.unwrap_or(f64::NAN),
            ci_lower,
            ci_upper,
            effect: r.effect.unwrap_or(f64::NAN),
            n1: r.n1,
            n2: r.n2.unwrap_or(0),
            method: r.method.to_string(),
            tail: tail_str.to_string(),
        }
    }
}

impl From<RegressionResult> for RegressionResultDto {
    fn from(r: RegressionResult) -> Self {
        RegressionResultDto {
            intercept: r.coefficients.first().copied().unwrap_or(f64::NAN),
            slope: r.coefficients.get(1).copied().unwrap_or(f64::NAN),
            r_squared: r.r_squared,
            coefficients: r.coefficients,
            residuals: r.residuals,
        }
    }
}

impl From<LogisticRegressionResult> for LogisticRegressionDto {
    fn from(r: LogisticRegressionResult) -> Self {
        LogisticRegressionDto {
            coefficients: r.coefficients,
            probabilities: r.probabilities,
            predictions: r.predictions,
        }
    }
}

impl From<KalmanFilterRunResult> for KalmanFilterRunDto {
    fn from(r: KalmanFilterRunResult) -> Self {
        KalmanFilterRunDto {
            states: r.states,
            covariance_diagonals: r.covariance_diagonals,
        }
    }
}

impl From<GaussianMixtureFitResult> for GaussianMixtureFitDto {
    fn from(r: GaussianMixtureFitResult) -> Self {
        GaussianMixtureFitDto {
            weights: r.weights,
            means: r.means,
            covariance_diagonals: r.covariance_diagonals,
            assignments: r.assignments,
            log_likelihood: r.log_likelihood,
        }
    }
}

impl From<RegularizedRegressionResult> for RegularizedRegressionDto {
    fn from(r: RegularizedRegressionResult) -> Self {
        RegularizedRegressionDto {
            coefficients: r.coefficients,
            residuals: r.residuals,
        }
    }
}

impl From<BayesianPosteriorResult> for BayesianPosteriorDto {
    fn from(r: BayesianPosteriorResult) -> Self {
        BayesianPosteriorDto {
            posterior_mean: r.posterior_mean,
            posterior_covariance: r.posterior_covariance,
        }
    }
}

impl From<BayesianEmResult> for BayesianEmDto {
    fn from(r: BayesianEmResult) -> Self {
        BayesianEmDto {
            prior_mean: r.prior_mean,
            prior_covariance: r.prior_covariance,
            noise_covariance: r.noise_covariance,
        }
    }
}
impl GrathDto for DescriptiveStatsDto {}
impl GrathDto for TestResultDto {}
impl GrathDto for RegressionResultDto {}
impl GrathDto for LogisticRegressionDto {}
impl GrathDto for KalmanFilterRunDto {}
impl GrathDto for GaussianMixtureFitDto {}
impl GrathDto for RegularizedRegressionDto {}
impl GrathDto for BayesianPosteriorDto {}
impl GrathDto for BayesianEmDto {}
