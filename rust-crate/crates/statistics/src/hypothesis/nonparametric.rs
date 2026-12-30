use super::*;

pub fn mann_whitney_u(x: &[f64], y: &[f64], tail: Tail, continuity: bool) -> Result<TestResult> {
    let xs = clean_finite(x);
    let ys = clean_finite(y);
    let n1 = xs.len();
    let n2 = ys.len();
    if n1 == 0 || n2 == 0 {
        return Err(StatisticsError::EmptyInput);
    }
    let mut all = Vec::with_capacity(n1 + n2);
    for (i, &v) in xs.iter().enumerate() {
        all.push((v, i, 0));
    }
    for (j, &v) in ys.iter().enumerate() {
        all.push((v, j, 1));
    }
    let combined: Vec<(f64, usize)> = all
        .iter()
        .enumerate()
        .map(|(i, (v, _, _))| (*v, i))
        .collect();
    let ranks_combined = average_ranks(&combined);
    let mut r1 = 0.0;
    let mut r2 = 0.0;
    for (i, (_v, _idx, g)) in all.iter().enumerate() {
        if *g == 0 {
            r1 += ranks_combined[i];
        } else {
            r2 += ranks_combined[i];
        }
    }
    let u1 = r1 - (n1 as f64) * (n1 as f64 + 1.0) / 2.0;
    let u2 = r2 - (n2 as f64) * (n2 as f64 + 1.0) / 2.0;
    let mut sorted_vals: Vec<f64> = all.iter().map(|(v, _, _)| *v).collect();
    sorted_vals.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let counts = tie_group_counts(&sorted_vals);
    let n = n1 + n2;
    let tie_c = tie_correction(&counts, n);
    let mu = (n1 as f64) * (n2 as f64) / 2.0;
    let sigma = ((n1 as f64) * (n2 as f64) * ((n + 1) as f64) / 12.0 * tie_c).sqrt();
    let cc = if continuity { 0.5 } else { 0.0 };
    let u_stat = u1.min(u2);
    let z = (u_stat + cc - mu) / sigma;
    let std_norm = Normal::new(0.0, 1.0).unwrap();
    let p_left = std_norm.cdf(z);
    let p_right = 1.0 - p_left;
    let p = tail_p(p_left, p_right, tail);
    let effect_r = Some((z.abs()) / (n as f64).sqrt());
    Ok(TestResult {
        stat: z,
        p_value: p,
        df1: None,
        df2: None,
        ci: None,
        effect: effect_r,
        n1,
        n2: Some(n2),
        method: "Mann-Whitney U test (normal approx)",
        tail,
    })
}

pub fn wilcoxon_signed_rank(
    x: &[f64],
    y: &[f64],
    tail: Tail,
    continuity: bool,
) -> Result<TestResult> {
    if x.len() != y.len() || x.is_empty() {
        return Err(StatisticsError::InvalidParameter {
            what: "wilcoxon::n",
            value: x.len().to_string(),
        });
    }
    let diffs: Vec<f64> = x
        .iter()
        .zip(y.iter())
        .filter_map(|(&a, &b)| {
            if a.is_finite() && b.is_finite() {
                let d = a - b;
                if d == 0.0 {
                    None
                } else {
                    Some(d)
                }
            } else {
                None
            }
        })
        .collect();
    let n = diffs.len();
    if n == 0 {
        return Err(StatisticsError::EmptyInput);
    }
    let abs_with_idx: Vec<(f64, usize)> = diffs
        .iter()
        .enumerate()
        .map(|(i, d)| (d.abs(), i))
        .collect();
    let ranks = average_ranks(&abs_with_idx);
    let mut w_plus = 0.0;
    let mut w_minus = 0.0;
    for (i, d) in diffs.iter().enumerate() {
        if *d > 0.0 {
            w_plus += ranks[i];
        } else {
            w_minus += ranks[i];
        }
    }
    let w = w_plus.min(w_minus);
    let mu = n as f64 * (n as f64 + 1.0) / 4.0;
    let mut sorted_abs: Vec<f64> = diffs.iter().map(|d| d.abs()).collect();
    sorted_abs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let counts = tie_group_counts(&sorted_abs);
    let tie_adj: f64 = counts
        .iter()
        .filter(|&&t| t > 1)
        .map(|&t| {
            let tf = t as f64;
            (tf * tf * tf - tf) / 48.0
        })
        .sum();
    let sigma2 = n as f64 * (n as f64 + 1.0) * (2.0 * n as f64 + 1.0) / 24.0 - tie_adj;
    let sigma = sigma2.sqrt();
    let cc = if continuity { 0.5 } else { 0.0 };
    let z = (w - mu + cc) / sigma;
    let std_norm = Normal::new(0.0, 1.0).unwrap();
    let p_left = std_norm.cdf(z);
    let p_right = 1.0 - p_left;
    let p = tail_p(p_left, p_right, tail);
    let effect_r = Some(z.abs() / (n as f64).sqrt());
    Ok(TestResult {
        stat: z,
        p_value: p,
        df1: None,
        df2: None,
        ci: None,
        effect: effect_r,
        n1: n,
        n2: None,
        method: "Wilcoxon signed-rank test (normal approx)",
        tail,
    })
}

pub fn kruskal_wallis(groups: &[&[f64]], tail: Tail) -> Result<TestResult> {
    let k = groups.len();
    if k < 2 {
        return Err(StatisticsError::InvalidParameter {
            what: "kruskal_wallis::k",
            value: k.to_string(),
        });
    }
    let mut clean_groups: Vec<Vec<f64>> = Vec::with_capacity(k);
    let mut n_total = 0usize;
    for g in groups {
        let c = clean_finite(g);
        if c.is_empty() {
            return Err(StatisticsError::EmptyInput);
        }
        n_total += c.len();
        clean_groups.push(c);
    }
    let mut combined: Vec<(f64, usize)> = Vec::with_capacity(n_total);
    for (gi, g) in clean_groups.iter().enumerate() {
        for &v in g {
            combined.push((v, gi));
        }
    }
    let mut values_only: Vec<f64> = combined.iter().map(|(v, _)| *v).collect();
    let ranks = average_ranks(
        &combined
            .iter()
            .enumerate()
            .map(|(i, (v, _))| (*v, i))
            .collect::<Vec<_>>(),
    );
    let mut rsum = vec![0.0f64; k];
    for (i, (_v, gi)) in combined.iter().enumerate() {
        rsum[*gi] += ranks[i];
    }
    let n = n_total as f64;
    let mut h = 0.0f64;
    for (gi, g) in clean_groups.iter().enumerate() {
        let ni = g.len() as f64;
        let ri = rsum[gi];
        h += ri * ri / ni;
    }
    h = 12.0 / (n * (n + 1.0)) * h - 3.0 * (n + 1.0);
    values_only.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let counts = tie_group_counts(&values_only);
    let c = tie_correction(&counts, n_total);
    let hc = if c > 0.0 { h / c } else { h };
    let df = (k - 1) as f64;
    let chisq = ChiSquare::new(df as usize).unwrap();
    let p_left = chisq.cdf(hc);
    let p_right = 1.0 - p_left;
    let p = tail_p(p_left, p_right, tail);
    let effect = Some(((hc - (k as f64 - 1.0)) / (n - k as f64)).max(0.0));
    Ok(TestResult {
        stat: hc,
        p_value: p,
        df1: Some(df),
        df2: None,
        ci: None,
        effect,
        n1: n_total,
        n2: Some(k),
        method: "Kruskal-Wallis H test",
        tail,
    })
}
