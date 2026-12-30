use super::*;

#[derive(Debug, Serialize, serde::Deserialize)]
pub struct LinearSystemValue {
    pub a: Vec<Vec<f64>>,
    pub b: Vec<f64>,
}
impl GrathDto for LinearSystemValue {}
pub struct LinearSystemApi;
impl GrathTypeApi for LinearSystemApi {
    type Target = LinearSystemValue;
    const TS_NAME: &'static str = "LinearSystem";
}
impl LinearSystemApi {
    pub fn ols_solve_linear_system(
        value: LinearSystemValue,
    ) -> std::result::Result<RegularizedRegressionDto, StatisticsError> {
        let a = matrix(value.a)?;
        let b = vector(value.b)?;
        let res = solve_linear_system_ols(&a, &b)?;
        Ok(RegularizedRegressionDto::from(res))
    }
}

#[derive(Debug, Serialize, serde::Deserialize)]
pub struct RegressionDataValue {
    pub x: Vec<Vec<f64>>,
    pub y: Vec<f64>,
}
impl GrathDto for RegressionDataValue {}
pub struct RegressionDataApi;
impl GrathTypeApi for RegressionDataApi {
    type Target = RegressionDataValue;
    const TS_NAME: &'static str = "RegressionData";
}
impl RegressionDataApi {
    pub fn ridge_regression(
        value: RegressionDataValue,
        alpha: f64,
    ) -> std::result::Result<RegularizedRegressionDto, StatisticsError> {
        let a = matrix(value.x)?;
        let b = vector(value.y)?;
        let res = ridge_regression(&a, &b, alpha)?;
        Ok(RegularizedRegressionDto::from(res))
    }

    pub fn lasso_regression(
        value: RegressionDataValue,
        alpha: f64,
        max_iter: usize,
        tol: f64,
    ) -> std::result::Result<RegularizedRegressionDto, StatisticsError> {
        let a = matrix(value.x)?;
        let b = vector(value.y)?;
        let res = lasso_regression(&a, &b, alpha, max_iter, tol)?;
        Ok(RegularizedRegressionDto::from(res))
    }

    pub fn logistic_regression(
        value: RegressionDataValue,
        alpha: f64,
        max_iter: usize,
    ) -> std::result::Result<LogisticRegressionDto, StatisticsError> {
        let x = matrix(value.x)?;
        let y = vector(value.y)?;
        let res = logistic_regression(&x, &y, alpha, max_iter)?;
        Ok(LogisticRegressionDto::from(res))
    }
}

#[derive(Debug, Serialize, serde::Deserialize)]
pub struct KalmanSeriesValue {
    pub initial_x: Vec<f64>,
    pub initial_p: Vec<Vec<f64>>,
    pub f: Vec<Vec<f64>>,
    pub h: Vec<Vec<f64>>,
    pub q: Vec<Vec<f64>>,
    pub r: Vec<Vec<f64>>,
    pub observations: Vec<Vec<f64>>,
}
impl GrathDto for KalmanSeriesValue {}
pub struct KalmanSeriesApi;
impl GrathTypeApi for KalmanSeriesApi {
    type Target = KalmanSeriesValue;
    const TS_NAME: &'static str = "KalmanSeries";
}
impl KalmanSeriesApi {
    pub fn kalman_filter(
        value: KalmanSeriesValue,
    ) -> std::result::Result<KalmanFilterRunDto, StatisticsError> {
        let initial_x = vector(value.initial_x)?;
        let initial_p = matrix(value.initial_p)?;
        let f = matrix(value.f)?;
        let h = matrix(value.h)?;
        let q = matrix(value.q)?;
        let r = matrix(value.r)?;
        let observations_mat = matrix(value.observations)?;
        let observations = matrix_rows_as_vectors(&observations_mat)?;

        let out = run_kalman_filter_model(initial_x, initial_p, f, h, q, r, &observations)?;
        Ok(KalmanFilterRunDto::from(out))
    }
}

#[derive(Debug, Serialize, serde::Deserialize)]
pub struct MixtureDataValue {
    pub data: Vec<Vec<f64>>,
}
impl GrathDto for MixtureDataValue {}
pub struct MixtureDataApi;
impl GrathTypeApi for MixtureDataApi {
    type Target = MixtureDataValue;
    const TS_NAME: &'static str = "MixtureData";
}
impl MixtureDataApi {
    pub fn gmm_fit(
        value: MixtureDataValue,
        k: usize,
        max_iter: usize,
        tol: f64,
    ) -> std::result::Result<GaussianMixtureFitDto, StatisticsError> {
        let data_mat = matrix(value.data)?;
        let data = matrix_rows_as_vectors(&data_mat)?;
        let out = run_gmm_fit_model(&data, k, max_iter, tol)?;
        Ok(GaussianMixtureFitDto::from(out))
    }
}

#[derive(Debug, Serialize, serde::Deserialize)]
pub struct BayesianDataValue {
    pub y: Vec<f64>,
    pub h: Vec<Vec<f64>>,
    pub prior_mean: Vec<f64>,
    pub prior_cov: Vec<Vec<f64>>,
    pub noise_cov: Vec<Vec<f64>>,
}
impl GrathDto for BayesianDataValue {}
pub struct BayesianDataApi;
impl GrathTypeApi for BayesianDataApi {
    type Target = BayesianDataValue;
    const TS_NAME: &'static str = "BayesianData";
}
impl BayesianDataApi {
    pub fn bayesian_estimation(
        value: BayesianDataValue,
    ) -> std::result::Result<BayesianPosteriorDto, StatisticsError> {
        let y = vector(value.y)?;
        let h = matrix(value.h)?;
        let prior_mean = vector(value.prior_mean)?;
        let prior_cov = matrix(value.prior_cov)?;
        let noise_cov = matrix(value.noise_cov)?;
        let out = bayesian_estimation(&y, &h, &prior_mean, &prior_cov, &noise_cov)?;
        Ok(BayesianPosteriorDto::from(out))
    }
}

#[derive(Debug, Serialize, serde::Deserialize)]
pub struct BayesianPrecisionDataValue {
    pub y: Vec<f64>,
    pub h: Vec<Vec<f64>>,
    pub prior_mean: Vec<f64>,
    pub prior_precision: Vec<Vec<f64>>,
    pub noise_cov: Vec<Vec<f64>>,
}
impl GrathDto for BayesianPrecisionDataValue {}
pub struct BayesianPrecisionDataApi;
impl GrathTypeApi for BayesianPrecisionDataApi {
    type Target = BayesianPrecisionDataValue;
    const TS_NAME: &'static str = "BayesianPrecisionData";
}
impl BayesianPrecisionDataApi {
    pub fn bayesian_estimation_with_precision(
        value: BayesianPrecisionDataValue,
    ) -> std::result::Result<BayesianPosteriorDto, StatisticsError> {
        let y = vector(value.y)?;
        let h = matrix(value.h)?;
        let prior_mean = vector(value.prior_mean)?;
        let prior_precision = matrix(value.prior_precision)?;
        let noise_cov = matrix(value.noise_cov)?;
        let out =
            bayesian_estimation_with_precision(&y, &h, &prior_mean, &prior_precision, &noise_cov)?;
        Ok(BayesianPosteriorDto::from(out))
    }
}

#[derive(Debug, Serialize, serde::Deserialize)]
pub struct BayesianEmDataValue {
    pub y: Vec<f64>,
    pub h: Vec<Vec<f64>>,
}
impl GrathDto for BayesianEmDataValue {}
pub struct BayesianEmDataApi;
impl GrathTypeApi for BayesianEmDataApi {
    type Target = BayesianEmDataValue;
    const TS_NAME: &'static str = "BayesianEmData";
}
impl BayesianEmDataApi {
    pub fn bayesian_em(
        value: BayesianEmDataValue,
        max_iter: usize,
        tol: f64,
    ) -> std::result::Result<BayesianEmDto, StatisticsError> {
        let y = vector(value.y)?;
        let h = matrix(value.h)?;
        let out = run_bayesian_em_model(&y, &h, max_iter, tol)?;
        Ok(BayesianEmDto::from(out))
    }
}
pub(super) fn vector(values: Vec<f64>) -> Result<Vector<f64>> {
    if values.is_empty() {
        return Err(StatisticsError::EmptyInput);
    }
    Ok(Vector::new(values))
}
pub(super) fn matrix(rows: Vec<Vec<f64>>) -> Result<Matrix<f64>> {
    let cols = rows.first().ok_or(StatisticsError::EmptyInput)?.len();
    if cols == 0 || rows.iter().any(|row| row.len() != cols) {
        return Err(StatisticsError::InvalidParameter {
            what: "matrix shape",
            value: "empty or ragged matrix".into(),
        });
    }
    Matrix::new(rows.len(), cols, rows.into_iter().flatten().collect()).map_err(|e| {
        StatisticsError::InvalidParameter {
            what: "matrix build",
            value: e.to_string(),
        }
    })
}
