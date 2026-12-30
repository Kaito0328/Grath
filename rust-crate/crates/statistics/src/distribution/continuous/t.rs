use crate::{
    distribution::continuous::{chi_square::ChiSquare, core::Distribution, normal::Normal},
    error::{Result, StatisticsError},
};
use special_functions::{beta::regularized_beta, gamma::log_gamma};
use std::f64::consts::PI;

pub struct T {
    nu: usize,
}

impl T {
    pub fn new(nu: usize) -> Result<Self> {
        if nu == 0 {
            return Err(StatisticsError::InvalidParameter {
                what: "T::nu",
                value: nu.to_string(),
            });
        }
        Ok(T { nu })
    }
}

impl Distribution for T {
    type Item = f64;
    fn mean(&self) -> f64 {
        if self.nu > 1 {
            0.0
        } else {
            f64::NAN
        }
    }

    fn variance(&self) -> f64 {
        if self.nu > 2 {
            self.nu as f64 / (self.nu - 2) as f64
        } else if self.nu == 2 {
            f64::INFINITY
        } else {
            f64::NAN
        }
    }

    fn mode(&self) -> Vec<f64> {
        vec![0.0]
    }

    fn pdf(&self, x: Self::Item) -> f64 {
        self.log_pdf(x).exp()
    }

    fn log_pdf(&self, x: Self::Item) -> f64 {
        let half_nu = self.nu as f64 / 2.0;
        let half_nu_plus_one = half_nu + 0.5;

        log_gamma(half_nu_plus_one)
            - log_gamma(half_nu)
            - 0.5 * (self.nu as f64 * PI).ln()
            - half_nu_plus_one * (1.0 + x * x / self.nu as f64).ln()
    }

    fn sample<R: rand::Rng + ?Sized>(&mut self, rng: &mut R) -> Self::Item {
        let mut normal = Normal::new(0.0, 1.0).unwrap();
        let mut chi_square = ChiSquare::new(self.nu).unwrap();
        let z = normal.sample(rng);
        let v = chi_square.sample(rng);
        z / (v / self.nu as f64).sqrt()
    }

    fn skewness(&self) -> Option<f64> {
        if self.nu > 3 {
            Some(0.0)
        } else {
            None
        }
    }

    fn kurtosis(&self) -> Option<f64> {
        if self.nu > 4 {
            Some(6.0 / (self.nu - 4) as f64)
        } else {
            None
        }
    }

    fn cdf(&self, x: Self::Item) -> f64 {
        student_cdf(self.nu as f64, x)
    }

    fn quantile(&self, p: f64) -> f64 {
        student_quantile(self.nu as f64, p)
    }
}

pub(crate) fn student_cdf(df: f64, x: f64) -> f64 {
    let tail = 0.5 * regularized_beta(df / 2.0, 0.5, df / (df + x * x));
    if x < 0.0 {
        tail
    } else {
        1.0 - tail
    }
}

pub(crate) fn student_quantile(df: f64, p: f64) -> f64 {
    if !(0.0..=1.0).contains(&p) {
        return f64::NAN;
    }
    if p == 0.5 {
        return 0.0;
    }
    if p > 0.5 {
        return -student_quantile(df, 1.0 - p);
    }
    if p == 0.0 {
        return f64::NEG_INFINITY;
    }
    let mut lo = -1.0;
    let mut hi = 0.0;
    while student_cdf(df, lo) > p {
        lo *= 2.0;
    }
    for _ in 0..64 {
        let mid = lo / 2.0 + hi / 2.0;
        if student_cdf(df, mid) < p {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    (lo + hi) / 2.0
}
