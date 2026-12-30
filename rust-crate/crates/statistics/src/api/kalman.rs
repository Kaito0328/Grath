use super::models::{matrix, vector};
use super::*;
use crate::modeling::{matrix_to_rows, KalmanFilter};

#[derive(Debug, Serialize, serde::Deserialize)]
pub struct KalmanStepValue {
    pub state: Vec<f64>,
    pub covariance: Vec<Vec<f64>>,
    pub f: Vec<Vec<f64>>,
    pub h: Vec<Vec<f64>>,
    pub q: Vec<Vec<f64>>,
    pub r: Vec<Vec<f64>>,
    pub observation: Vec<f64>,
}

#[derive(Debug, Serialize, serde::Deserialize)]
pub struct KalmanStepResult {
    pub filtered_covariance: Vec<Vec<f64>>,
    pub filtered_state: Vec<f64>,
    pub innovation: Vec<f64>,
    pub innovation_covariance: Vec<Vec<f64>>,
    pub kalman_gain: Vec<Vec<f64>>,
    pub predicted_covariance: Vec<Vec<f64>>,
    pub predicted_state: Vec<f64>,
}

impl GrathDto for KalmanStepValue {}
impl GrathDto for KalmanStepResult {}

pub struct KalmanStepApi;
impl GrathTypeApi for KalmanStepApi {
    type Target = KalmanStepValue;
    const TS_NAME: &'static str = "KalmanStep";
}

impl KalmanStepApi {
    pub fn advance(
        value: KalmanStepValue,
    ) -> std::result::Result<KalmanStepResult, StatisticsError> {
        let mut filter = KalmanFilter::new(
            vector(value.state)?,
            matrix(value.covariance)?,
            matrix(value.f)?,
            matrix(value.h)?,
            matrix(value.q)?,
            matrix(value.r)?,
        )?;
        filter.predict();
        let predicted_state = filter.state().as_slice().to_vec();
        let predicted_covariance = matrix_to_rows(filter.covariance());
        let (innovation, s, k) = filter.correct(&vector(value.observation)?)?;
        Ok(KalmanStepResult {
            predicted_state,
            predicted_covariance,
            innovation: innovation.as_slice().to_vec(),
            innovation_covariance: matrix_to_rows(&s),
            kalman_gain: matrix_to_rows(&k),
            filtered_state: filter.state().as_slice().to_vec(),
            filtered_covariance: matrix_to_rows(filter.covariance()),
        })
    }
}
