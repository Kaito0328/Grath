use crate::common::{clean_finite, welford_sample_variance};
use crate::distribution::continuous::{
    chi_square::ChiSquare,
    core::Distribution,
    f::F,
    normal::Normal,
    t::{student_cdf, student_quantile, T},
};
use crate::error::{Result, StatisticsError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tail {
    TwoSided,
    Less,
    Greater,
}

#[derive(Debug, Clone)]
pub struct TestResult {
    pub stat: f64,
    pub p_value: f64,
    pub df1: Option<f64>,
    pub df2: Option<f64>,
    pub ci: Option<(f64, f64)>,
    pub effect: Option<f64>,
    pub n1: usize,
    pub n2: Option<usize>,
    pub method: &'static str,
    pub tail: Tail,
}

fn tail_p(p_left: f64, p_right: f64, tail: Tail) -> f64 {
    match tail {
        Tail::Less => p_left,
        Tail::Greater => p_right,
        Tail::TwoSided => (2.0 * p_left.min(p_right)).min(1.0),
    }
}

fn mean_var(xs: &[f64]) -> Result<(f64, f64)> {
    let clean = clean_finite(xs);
    if clean.len() < 2 {
        return Err(StatisticsError::EmptyInput);
    }
    let n = clean.len() as f64;
    let mean = clean.iter().sum::<f64>() / n;
    let (_, s2) = welford_sample_variance(&clean).ok_or(StatisticsError::DomainError {
        what: "variance",
        details: "failed",
    })?;
    if !s2.is_finite() {
        return Err(StatisticsError::DomainError {
            what: "variance",
            details: "non-finite",
        });
    }
    Ok((mean, s2))
}

pub fn one_way_anova(groups: &[&[f64]], tail: Tail) -> Result<TestResult> {
    let k = groups.len();
    if k < 2 {
        return Err(StatisticsError::InvalidParameter {
            what: "one_way_anova::k",
            value: k.to_string(),
        });
    }
    let mut ns = Vec::with_capacity(k);
    let mut means = Vec::with_capacity(k);
    let mut ss_within = 0.0f64;
    let mut n_total = 0usize;
    for g in groups {
        let clean = clean_finite(g);
        if clean.len() < 2 {
            return Err(StatisticsError::InvalidParameter {
                what: "one_way_anova::group_size",
                value: clean.len().to_string(),
            });
        }
        let n = clean.len();
        let mean = clean.iter().sum::<f64>() / n as f64;
        let (_, s2) = welford_sample_variance(&clean).ok_or(StatisticsError::DomainError {
            what: "variance",
            details: "failed",
        })?;
        ns.push(n);
        means.push(mean);
        ss_within += s2 * (n as f64 - 1.0);
        n_total += n;
    }
    let grand_mean = {
        let mut s = 0.0;
        for (i, &n) in ns.iter().enumerate() {
            s += means[i] * n as f64;
        }
        s / n_total as f64
    };
    let mut ss_between = 0.0f64;
    for (i, &n) in ns.iter().enumerate() {
        let d = means[i] - grand_mean;
        ss_between += n as f64 * d * d;
    }
    let df_between = (k - 1) as f64;
    let df_within = (n_total - k) as f64;
    if df_within <= 0.0 {
        return Err(StatisticsError::DomainError {
            what: "one_way_anova",
            details: "df_within <= 0",
        });
    }
    let ms_between = ss_between / df_between.max(1.0);
    let ms_within = ss_within / df_within;
    if ms_within == 0.0 {
        return Err(StatisticsError::DomainError {
            what: "one_way_anova",
            details: "MS_within = 0",
        });
    }
    let f_stat = ms_between / ms_within;
    let fdist = F::new(df_between as usize, df_within as usize).unwrap();
    let p_left = fdist.cdf(f_stat);
    let p_right = 1.0 - p_left;
    let p = tail_p(p_left, p_right, tail);
    let eta2 = if (ss_between + ss_within) > 0.0 {
        Some(ss_between / (ss_between + ss_within))
    } else {
        None
    };
    Ok(TestResult {
        stat: f_stat,
        p_value: p,
        df1: Some(df_between),
        df2: Some(df_within),
        ci: None,
        effect: eta2,
        n1: n_total,
        n2: Some(k),
        method: "One-way ANOVA",
        tail,
    })
}

pub fn correlation_t_test(
    x: &[f64],
    y: &[f64],
    tail: Tail,
    alpha: Option<f64>,
) -> Result<TestResult> {
    if x.len() != y.len() || x.len() < 3 {
        return Err(StatisticsError::InvalidParameter {
            what: "correlation::n",
            value: x.len().to_string(),
        });
    }
    let mut xs = Vec::new();
    let mut ys = Vec::new();
    for (&a, &b) in x.iter().zip(y.iter()) {
        if a.is_finite() && b.is_finite() {
            xs.push(a);
            ys.push(b);
        }
    }
    let n = xs.len();
    if n < 3 {
        return Err(StatisticsError::EmptyInput);
    }
    let mean_x = xs.iter().sum::<f64>() / n as f64;
    let mean_y = ys.iter().sum::<f64>() / n as f64;
    let mut sxx = 0.0;
    let mut syy = 0.0;
    let mut sxy = 0.0;
    for i in 0..n {
        let dx = xs[i] - mean_x;
        let dy = ys[i] - mean_y;
        sxx += dx * dx;
        syy += dy * dy;
        sxy += dx * dy;
    }
    if sxx == 0.0 || syy == 0.0 {
        return Err(StatisticsError::DomainError {
            what: "correlation",
            details: "zero variance",
        });
    }
    let r = sxy / (sxx.sqrt() * syy.sqrt());
    let df = (n - 2) as f64;
    let t = r * (df / (1.0 - r * r).max(1e-16)).sqrt();
    let tdist = T::new(n - 2).unwrap();
    let p_left = tdist.cdf(t);
    let p_right = 1.0 - p_left;
    let p = tail_p(p_left, p_right, tail);
    let ci = if let Some(a) = alpha {
        if a > 0.0 && a < 1.0 && n > 3 {
            let z = 0.5 * ((1.0 + r) / (1.0 - r)).ln();
            let se = 1.0 / (n as f64 - 3.0).sqrt();
            let zcrit = Normal::new(0.0, 1.0).unwrap().quantile(1.0 - 0.5 * a).abs();
            let zlo = z - zcrit * se;
            let zhi = z + zcrit * se;
            let rlo = (zlo.tanh()).max(-1.0);
            let rhi = (zhi.tanh()).min(1.0);
            Some((rlo, rhi))
        } else {
            None
        }
    } else {
        None
    };
    Ok(TestResult {
        stat: t,
        p_value: p,
        df1: Some(df),
        df2: None,
        ci,
        effect: Some(r),
        n1: n,
        n2: None,
        method: "Pearson correlation t-test",
        tail,
    })
}

mod parametric;
pub use parametric::*;
mod chi_square;
pub use chi_square::*;
mod proportions;
pub use proportions::*;
mod rank;
use rank::*;
mod nonparametric;
pub use nonparametric::*;
