use super::*;

impl KalmanFilter {
    pub fn new(
        initial_x: Vector<f64>,
        initial_p: Matrix<f64>,
        f: Matrix<f64>,
        h: Matrix<f64>,
        q: Matrix<f64>,
        r: Matrix<f64>,
    ) -> StatisticsResult<Self> {
        let n = initial_x.len();
        if n == 0 {
            return Err(StatisticsError::EmptyInput);
        }
        if initial_p.rows != n || initial_p.cols != n {
            return Err(StatisticsError::InvalidParameter {
                what: "initial_p",
                value: format!(
                    "expected {}x{}, got {}x{}",
                    n, n, initial_p.rows, initial_p.cols
                ),
            });
        }
        if f.rows != n || f.cols != n {
            return Err(StatisticsError::InvalidParameter {
                what: "f",
                value: format!("expected {}x{}, got {}x{}", n, n, f.rows, f.cols),
            });
        }
        if q.rows != n || q.cols != n {
            return Err(StatisticsError::InvalidParameter {
                what: "q",
                value: format!("expected {}x{}, got {}x{}", n, n, q.rows, q.cols),
            });
        }
        if h.cols != n {
            return Err(StatisticsError::InvalidParameter {
                what: "h",
                value: format!("expected {} cols, got {}", n, h.cols),
            });
        }
        let m = h.rows;
        if r.rows != m || r.cols != m {
            return Err(StatisticsError::InvalidParameter {
                what: "r",
                value: format!("expected {}x{}, got {}x{}", m, m, r.rows, r.cols),
            });
        }

        Ok(Self {
            x: initial_x,
            p: initial_p,
            f,
            h,
            q,
            r,
        })
    }

    pub fn predict(&mut self) {
        self.x = &self.f * &self.x;
        self.p = &self.f * &self.p * &self.f.transpose() + &self.q;
    }

    pub fn update(&mut self, z: &Vector<f64>) -> StatisticsResult<()> {
        self.correct(z).map(|_| ())
    }

    pub(crate) fn correct(
        &mut self,
        z: &Vector<f64>,
    ) -> StatisticsResult<(Vector<f64>, Matrix<f64>, Matrix<f64>)> {
        if z.len() != self.h.rows {
            return Err(StatisticsError::InvalidParameter {
                what: "z",
                value: format!("expected len {}, got {}", self.h.rows, z.len()),
            });
        }

        let s = &self.h * &self.p * &self.h.transpose() + &self.r;
        let pht = &self.p * &self.h.transpose();
        let y = s.transpose().solve_matrix(&pht.transpose()).map_err(|e| {
            StatisticsError::InvalidParameter {
                what: "kalman gain solve",
                value: e.to_string(),
            }
        })?;
        let k = y.transpose();

        let innovation = z - &self.h * &self.x;
        self.x = &self.x + &k * &innovation;
        let i_kh = &Matrix::identity(self.p.rows) - &(&k * &self.h);
        self.p = &(&i_kh * &self.p) * &i_kh.transpose() + &(&k * &self.r) * &k.transpose();
        Ok((innovation, s, k))
    }

    pub fn state(&self) -> &Vector<f64> {
        &self.x
    }

    pub fn covariance(&self) -> &Matrix<f64> {
        &self.p
    }
}

pub(super) fn matrix_diag(m: &Matrix<f64>) -> Vec<f64> {
    let n = std::cmp::min(m.rows, m.cols);
    (0..n).map(|i| m[(i, i)]).collect()
}

pub fn run_kalman_filter(
    initial_x: Vector<f64>,
    initial_p: Matrix<f64>,
    f: Matrix<f64>,
    h: Matrix<f64>,
    q: Matrix<f64>,
    r: Matrix<f64>,
    observations: &[Vector<f64>],
) -> StatisticsResult<KalmanFilterRunResult> {
    if observations.is_empty() {
        return Err(StatisticsError::EmptyInput);
    }

    let mut filter = KalmanFilter::new(initial_x, initial_p, f, h, q, r)?;
    let mut states = Vec::with_capacity(observations.len());
    let mut covariance_diagonals = Vec::with_capacity(observations.len());

    for z in observations {
        filter.predict();
        filter.update(z)?;
        states.push(filter.state().as_slice().to_vec());
        covariance_diagonals.push(matrix_diag(filter.covariance()));
    }

    Ok(KalmanFilterRunResult {
        states,
        covariance_diagonals,
    })
}
