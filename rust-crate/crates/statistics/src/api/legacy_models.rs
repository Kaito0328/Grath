use super::*;

impl StatisticsApi {
    pub fn run_ols_solve_linear_system(a_matrix_csv: String, b_csv: String) -> Result<String> {
        to_json(&LinearSystemApi::ols_solve_linear_system(
            LinearSystemValue {
                a: parse_matrix_rows(&a_matrix_csv)?,
                b: parse_csv(&b_csv)?,
            },
        )?)
    }

    pub fn run_ridge_regression(x_matrix_csv: String, y_csv: String, alpha: f64) -> Result<String> {
        to_json(&RegressionDataApi::ridge_regression(
            RegressionDataValue {
                x: parse_matrix_rows(&x_matrix_csv)?,
                y: parse_csv(&y_csv)?,
            },
            alpha,
        )?)
    }

    pub fn run_lasso_regression(
        x_matrix_csv: String,
        y_csv: String,
        alpha: f64,
        max_iter: usize,
        tol: f64,
    ) -> Result<String> {
        to_json(&RegressionDataApi::lasso_regression(
            RegressionDataValue {
                x: parse_matrix_rows(&x_matrix_csv)?,
                y: parse_csv(&y_csv)?,
            },
            alpha,
            max_iter,
            tol,
        )?)
    }

    pub fn run_logistic_regression(
        x_matrix_csv: String,
        y_csv: String,
        alpha: f64,
        max_iter: usize,
    ) -> Result<String> {
        to_json(&RegressionDataApi::logistic_regression(
            RegressionDataValue {
                x: parse_matrix_rows(&x_matrix_csv)?,
                y: parse_csv(&y_csv)?,
            },
            alpha,
            max_iter,
        )?)
    }

    pub fn logistic_predict_proba(coefficients_csv: String, x_csv: String) -> Result<f64> {
        let coefficients = parse_vector(&coefficients_csv)?;
        let x = parse_vector(&x_csv)?;
        logistic_predict_proba(&coefficients, &x)
    }

    pub fn logistic_predict(coefficients_csv: String, x_csv: String) -> Result<f64> {
        let coefficients = parse_vector(&coefficients_csv)?;
        let x = parse_vector(&x_csv)?;
        logistic_predict(&coefficients, &x)
    }

    pub fn run_kalman_filter_step(
        state_csv: String,
        covariance_matrix_csv: String,
        f_matrix_csv: String,
        h_matrix_csv: String,
        q_matrix_csv: String,
        r_matrix_csv: String,
        observation_csv: String,
    ) -> Result<String> {
        to_json(&KalmanStepApi::advance(KalmanStepValue {
            state: parse_csv(&state_csv)?,
            covariance: parse_matrix_rows(&covariance_matrix_csv)?,
            f: parse_matrix_rows(&f_matrix_csv)?,
            h: parse_matrix_rows(&h_matrix_csv)?,
            q: parse_matrix_rows(&q_matrix_csv)?,
            r: parse_matrix_rows(&r_matrix_csv)?,
            observation: parse_csv(&observation_csv)?,
        })?)
    }

    pub fn run_kalman_filter(
        initial_x_csv: String,
        initial_p_matrix_csv: String,
        f_matrix_csv: String,
        h_matrix_csv: String,
        q_matrix_csv: String,
        r_matrix_csv: String,
        observations_matrix_csv: String,
    ) -> Result<String> {
        to_json(&KalmanSeriesApi::kalman_filter(KalmanSeriesValue {
            initial_x: parse_csv(&initial_x_csv)?,
            initial_p: parse_matrix_rows(&initial_p_matrix_csv)?,
            f: parse_matrix_rows(&f_matrix_csv)?,
            h: parse_matrix_rows(&h_matrix_csv)?,
            q: parse_matrix_rows(&q_matrix_csv)?,
            r: parse_matrix_rows(&r_matrix_csv)?,
            observations: parse_matrix_rows(&observations_matrix_csv)?,
        })?)
    }

    pub fn run_gmm_fit(
        data_matrix_csv: String,
        k: usize,
        max_iter: usize,
        tol: f64,
    ) -> Result<String> {
        to_json(&MixtureDataApi::gmm_fit(
            MixtureDataValue {
                data: parse_matrix_rows(&data_matrix_csv)?,
            },
            k,
            max_iter,
            tol,
        )?)
    }

    pub fn run_gmm_pdf(
        data_matrix_csv: String,
        x_csv: String,
        k: usize,
        max_iter: usize,
        tol: f64,
    ) -> Result<f64> {
        let data_mat = parse_matrix(&data_matrix_csv)?;
        let data = matrix_rows_as_vectors(&data_mat)?;
        let x = parse_vector(&x_csv)?;
        run_gmm_pdf_model(&data, &x, k, max_iter, tol)
    }

    pub fn run_gmm_log_pdf(
        data_matrix_csv: String,
        x_csv: String,
        k: usize,
        max_iter: usize,
        tol: f64,
    ) -> Result<f64> {
        let data_mat = parse_matrix(&data_matrix_csv)?;
        let data = matrix_rows_as_vectors(&data_mat)?;
        let x = parse_vector(&x_csv)?;
        run_gmm_log_pdf_model(&data, &x, k, max_iter, tol)
    }

    pub fn run_gmm_predict_proba(
        data_matrix_csv: String,
        x_csv: String,
        k: usize,
        max_iter: usize,
        tol: f64,
    ) -> Result<String> {
        let data_mat = parse_matrix(&data_matrix_csv)?;
        let data = matrix_rows_as_vectors(&data_mat)?;
        let x = parse_vector(&x_csv)?;
        let out = run_gmm_predict_proba_model(&data, &x, k, max_iter, tol)?;
        to_json(&out)
    }

    pub fn run_gmm_predict(
        data_matrix_csv: String,
        x_csv: String,
        k: usize,
        max_iter: usize,
        tol: f64,
    ) -> Result<usize> {
        let data_mat = parse_matrix(&data_matrix_csv)?;
        let data = matrix_rows_as_vectors(&data_mat)?;
        let x = parse_vector(&x_csv)?;
        run_gmm_predict_model(&data, &x, k, max_iter, tol)
    }

    pub fn run_bayesian_estimation(
        y_csv: String,
        h_matrix_csv: String,
        prior_mean_csv: String,
        prior_cov_matrix_csv: String,
        noise_cov_matrix_csv: String,
    ) -> Result<String> {
        to_json(&BayesianDataApi::bayesian_estimation(BayesianDataValue {
            y: parse_csv(&y_csv)?,
            h: parse_matrix_rows(&h_matrix_csv)?,
            prior_mean: parse_csv(&prior_mean_csv)?,
            prior_cov: parse_matrix_rows(&prior_cov_matrix_csv)?,
            noise_cov: parse_matrix_rows(&noise_cov_matrix_csv)?,
        })?)
    }

    pub fn run_bayesian_estimation_with_precision(
        y_csv: String,
        h_matrix_csv: String,
        prior_mean_csv: String,
        prior_precision_matrix_csv: String,
        noise_cov_matrix_csv: String,
    ) -> Result<String> {
        to_json(
            &BayesianPrecisionDataApi::bayesian_estimation_with_precision(
                BayesianPrecisionDataValue {
                    y: parse_csv(&y_csv)?,
                    h: parse_matrix_rows(&h_matrix_csv)?,
                    prior_mean: parse_csv(&prior_mean_csv)?,
                    prior_precision: parse_matrix_rows(&prior_precision_matrix_csv)?,
                    noise_cov: parse_matrix_rows(&noise_cov_matrix_csv)?,
                },
            )?,
        )
    }

    pub fn run_bayesian_em(
        y_csv: String,
        h_matrix_csv: String,
        max_iter: usize,
        tol: f64,
    ) -> Result<String> {
        to_json(&BayesianEmDataApi::bayesian_em(
            BayesianEmDataValue {
                y: parse_csv(&y_csv)?,
                h: parse_matrix_rows(&h_matrix_csv)?,
            },
            max_iter,
            tol,
        )?)
    }
}
