use super::*;

pub fn one_sample_t(xs: &[f64], mu0: f64, tail: Tail, alpha: Option<f64>) -> Result<TestResult> {
    let (mean, s2) = mean_var(xs)?;
    let n = clean_finite(xs).len();
    let se = (s2 / n as f64).sqrt();
    if se == 0.0 {
        return Err(StatisticsError::DomainError {
            what: "one_sample_t",
            details: "zero standard error",
        });
    }
    let t = (mean - mu0) / se;
    let df = (n - 1) as f64;
    let tdist = T::new(n - 1).unwrap();
    let p_left = tdist.cdf(t);
    let p_right = 1.0 - p_left;
    let p = tail_p(p_left, p_right, tail);

    let ci = if let Some(a) = alpha {
        if a > 0.0 && a < 1.0 {
            let q = 1.0 - 0.5 * a;
            let crit = tdist.quantile(q).abs();
            let half = crit * se;
            Some((mean - half, mean + half))
        } else {
            None
        }
    } else {
        None
    };

    let effect = Some((mean - mu0) / s2.sqrt());
    Ok(TestResult {
        stat: t,
        p_value: p,
        df1: Some(df),
        df2: None,
        ci,
        effect,
        n1: n,
        n2: None,
        method: "one-sample t-test",
        tail,
    })
}

pub fn two_sample_t_welch(
    x: &[f64],
    y: &[f64],
    tail: Tail,
    alpha: Option<f64>,
) -> Result<TestResult> {
    let (mx, sx2) = mean_var(x)?;
    let (my, sy2) = mean_var(y)?;
    let nx = clean_finite(x).len();
    let ny = clean_finite(y).len();
    let se2 = sx2 / nx as f64 + sy2 / ny as f64;
    let se = se2.sqrt();
    if se == 0.0 {
        return Err(StatisticsError::DomainError {
            what: "two_sample_t_welch",
            details: "zero standard error",
        });
    }
    let t = (mx - my) / se;
    let df = se2 * se2
        / ((sx2 / nx as f64).powi(2) / (nx as f64 - 1.0)
            + (sy2 / ny as f64).powi(2) / (ny as f64 - 1.0));
    let p_left = student_cdf(df, t);
    let p_right = 1.0 - p_left;
    let p = tail_p(p_left, p_right, tail);
    let ci = if let Some(a) = alpha {
        if a > 0.0 && a < 1.0 {
            let q = 1.0 - 0.5 * a;
            let crit = student_quantile(df, q).abs();
            let half = crit * se;
            Some(((mx - my) - half, (mx - my) + half))
        } else {
            None
        }
    } else {
        None
    };
    let effect = Some((mx - my) / ((sx2 + sy2) / 2.0).sqrt());
    Ok(TestResult {
        stat: t,
        p_value: p,
        df1: Some(df),
        df2: None,
        ci,
        effect,
        n1: nx,
        n2: Some(ny),
        method: "Welch two-sample t-test",
        tail,
    })
}

pub fn two_sample_t_pooled(
    x: &[f64],
    y: &[f64],
    tail: Tail,
    alpha: Option<f64>,
) -> Result<TestResult> {
    let (mx, sx2) = mean_var(x)?;
    let (my, sy2) = mean_var(y)?;
    let nx = clean_finite(x).len();
    let ny = clean_finite(y).len();
    let df = (nx + ny - 2) as f64;
    let sp2 = (((nx - 1) as f64) * sx2 + ((ny - 1) as f64) * sy2) / df;
    let se = (sp2 * (1.0 / nx as f64 + 1.0 / ny as f64)).sqrt();
    if se == 0.0 {
        return Err(StatisticsError::DomainError {
            what: "two_sample_t_pooled",
            details: "zero standard error",
        });
    }
    let t = (mx - my) / se;
    let tdist = T::new(nx + ny - 2).unwrap();
    let p_left = tdist.cdf(t);
    let p_right = 1.0 - p_left;
    let p = tail_p(p_left, p_right, tail);
    let ci = if let Some(a) = alpha {
        if a > 0.0 && a < 1.0 {
            let q = 1.0 - 0.5 * a;
            let crit = tdist.quantile(q).abs();
            let half = crit * se;
            Some(((mx - my) - half, (mx - my) + half))
        } else {
            None
        }
    } else {
        None
    };
    let effect = Some((mx - my) / sp2.sqrt());
    Ok(TestResult {
        stat: t,
        p_value: p,
        df1: Some(df),
        df2: None,
        ci,
        effect,
        n1: nx,
        n2: Some(ny),
        method: "Pooled two-sample t-test",
        tail,
    })
}

pub fn f_test_variance_ratio(
    x: &[f64],
    y: &[f64],
    tail: Tail,
    alpha: Option<f64>,
) -> Result<TestResult> {
    let (_, sx2) = mean_var(x)?;
    let (_, sy2) = mean_var(y)?;
    let nx = clean_finite(x).len();
    let ny = clean_finite(y).len();
    let f_stat = sx2 / sy2;
    let d1 = (nx - 1) as usize;
    let d2 = (ny - 1) as usize;
    let fdist = F::new(d1, d2).unwrap();
    let p_left = fdist.cdf(f_stat);
    let p_right = 1.0 - p_left;
    let p = tail_p(p_left, p_right, tail);
    let ci = if let Some(a) = alpha {
        if a > 0.0 && a < 1.0 {
            let lower_q = fdist.quantile(a / 2.0);
            let upper_q = fdist.quantile(1.0 - a / 2.0);
            Some((sx2 / upper_q, sx2 / lower_q))
        } else {
            None
        }
    } else {
        None
    };
    Ok(TestResult {
        stat: f_stat,
        p_value: p,
        df1: Some(d1 as f64),
        df2: Some(d2 as f64),
        ci,
        effect: None,
        n1: nx,
        n2: Some(ny),
        method: "F test variance ratio",
        tail,
    })
}
