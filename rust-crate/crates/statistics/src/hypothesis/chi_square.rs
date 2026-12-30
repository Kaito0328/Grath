use super::*;

pub fn chisq_gof(obs: &[f64], exp: &[f64], tail: Tail) -> Result<TestResult> {
    if obs.len() != exp.len() || obs.len() < 2 {
        return Err(StatisticsError::EmptyInput);
    }
    if !exp.iter().all(|&e| e.is_finite() && e > 0.0) {
        return Err(StatisticsError::InvalidParameter {
            what: "chisq_gof::exp",
            value: format!("{exp:?}"),
        });
    }
    if !obs.iter().all(|&o| o.is_finite() && o >= 0.0) {
        return Err(StatisticsError::InvalidParameter {
            what: "chisq_gof::obs",
            value: format!("{obs:?}"),
        });
    }
    let total: f64 = obs.iter().sum();
    let expected: f64 = exp.iter().sum();
    if !total.is_finite()
        || !expected.is_finite()
        || total <= 0.0
        || (total - expected).abs() > total * 1e-8
    {
        return Err(StatisticsError::DomainError {
            what: "chisq_gof",
            details: "totals must match and be positive",
        });
    }
    let stat: f64 = obs
        .iter()
        .zip(exp.iter())
        .map(|(o, e)| {
            let d = o - e;
            d * d / e
        })
        .sum();
    let df = (obs.len() - 1) as f64;
    let chisq = ChiSquare::new(df as usize).unwrap();
    let p_left = chisq.cdf(stat);
    let p_right = 1.0 - p_left;
    let p = tail_p(p_left, p_right, tail);
    Ok(TestResult {
        stat,
        p_value: p,
        df1: Some(df),
        df2: None,
        ci: None,
        effect: None,
        n1: obs.len(),
        n2: None,
        method: "Chi-square goodness-of-fit",
        tail,
    })
}

pub fn chisq_independence(table: &[&[u64]], tail: Tail) -> Result<TestResult> {
    let r = table.len();
    if r < 2 {
        return Err(StatisticsError::InvalidParameter {
            what: "chisq_independence::rows",
            value: r.to_string(),
        });
    }
    let c = table[0].len();
    if c < 2 || !table.iter().all(|row| row.len() == c) {
        return Err(StatisticsError::InvalidParameter {
            what: "chisq_independence::cols",
            value: c.to_string(),
        });
    }
    let mut row_sum = vec![0f64; r];
    let mut col_sum = vec![0f64; c];
    let mut grand: f64 = 0.0;
    for (i, row) in table.iter().enumerate() {
        for (j, &v) in row.iter().enumerate() {
            let vf = v as f64;
            row_sum[i] += vf;
            col_sum[j] += vf;
            grand += vf;
        }
    }
    if grand == 0.0 {
        return Err(StatisticsError::EmptyInput);
    }
    let mut stat = 0.0;
    for i in 0..r {
        for j in 0..c {
            let e = row_sum[i] * col_sum[j] / grand;
            if e <= 0.0 {
                return Err(StatisticsError::DomainError {
                    what: "chisq_independence",
                    details: "expected cell <= 0",
                });
            }
            let o = table[i][j] as f64;
            let d = o - e;
            stat += d * d / e;
        }
    }
    let df1 = ((r - 1) * (c - 1)) as f64;
    let chisq = ChiSquare::new(df1 as usize).unwrap();
    let p_left = chisq.cdf(stat);
    let p_right = 1.0 - p_left;
    let p = tail_p(p_left, p_right, tail);
    Ok(TestResult {
        stat,
        p_value: p,
        df1: Some(df1),
        df2: None,
        ci: None,
        effect: None,
        n1: r,
        n2: Some(c),
        method: "Chi-square independence test",
        tail,
    })
}
