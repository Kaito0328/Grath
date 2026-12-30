use super::*;

pub fn z_test_proportion(
    successes: u64,
    n: u64,
    p0: f64,
    tail: Tail,
    alpha: Option<f64>,
) -> Result<TestResult> {
    if n == 0 {
        return Err(StatisticsError::EmptyInput);
    }
    if !(0.0..=1.0).contains(&p0) || p0.is_nan() {
        return Err(StatisticsError::InvalidParameter {
            what: "z_test_proportion::p0",
            value: p0.to_string(),
        });
    }
    if successes > n {
        return Err(StatisticsError::InvalidParameter {
            what: "z_test_proportion::successes",
            value: successes.to_string(),
        });
    }
    let phat = successes as f64 / n as f64;
    let se = (p0 * (1.0 - p0) / n as f64).sqrt();
    if se == 0.0 {
        return Err(StatisticsError::DomainError {
            what: "z_test_proportion",
            details: "zero standard error",
        });
    }
    let z = (phat - p0) / se;
    let std_norm = Normal::new(0.0, 1.0).unwrap();
    let p_left = std_norm.cdf(z);
    let p_right = 1.0 - p_left;
    let p = tail_p(p_left, p_right, tail);
    let ci = if let Some(a) = alpha {
        if a > 0.0 && a < 1.0 {
            let crit = Normal::new(0.0, 1.0).unwrap().quantile(1.0 - 0.5 * a).abs();
            let half = crit * (phat * (1.0 - phat) / n as f64).sqrt();
            Some(((phat - half).max(0.0), (phat + half).min(1.0)))
        } else {
            None
        }
    } else {
        None
    };
    Ok(TestResult {
        stat: z,
        p_value: p,
        df1: None,
        df2: None,
        ci,
        effect: None,
        n1: n as usize,
        n2: None,
        method: "One-sample proportion z-test",
        tail,
    })
}

pub fn z_test_two_proportions(
    x1: u64,
    n1: u64,
    x2: u64,
    n2: u64,
    tail: Tail,
    alpha: Option<f64>,
) -> Result<TestResult> {
    if n1 == 0 || n2 == 0 {
        return Err(StatisticsError::EmptyInput);
    }
    if x1 > n1 || x2 > n2 {
        return Err(StatisticsError::InvalidParameter {
            what: "z_test_two_proportions::counts",
            value: format!("({x1}/{n1},{x2}/{n2})"),
        });
    }
    let p1 = x1 as f64 / n1 as f64;
    let p2 = x2 as f64 / n2 as f64;
    let p_pool = (x1 + x2) as f64 / (n1 + n2) as f64;
    let se0 = (p_pool * (1.0 - p_pool) * (1.0 / n1 as f64 + 1.0 / n2 as f64)).sqrt();
    if se0 == 0.0 {
        return Err(StatisticsError::DomainError {
            what: "z_test_two_proportions",
            details: "zero standard error",
        });
    }
    let z = (p1 - p2) / se0;
    let std_norm = Normal::new(0.0, 1.0).unwrap();
    let p_left = std_norm.cdf(z);
    let p_right = 1.0 - p_left;
    let p = tail_p(p_left, p_right, tail);
    let ci = if let Some(a) = alpha {
        if a > 0.0 && a < 1.0 {
            let crit = std_norm.quantile(1.0 - 0.5 * a).abs();
            let se = (p1 * (1.0 - p1) / n1 as f64 + p2 * (1.0 - p2) / n2 as f64).sqrt();
            let half = crit * se;
            Some(((p1 - p2 - half).max(-1.0), (p1 - p2 + half).min(1.0)))
        } else {
            None
        }
    } else {
        None
    };
    Ok(TestResult {
        stat: z,
        p_value: p,
        df1: None,
        df2: None,
        ci,
        effect: Some(p1 - p2),
        n1: n1 as usize,
        n2: Some(n2 as usize),
        method: "Two-sample proportion z-test",
        tail,
    })
}
