pub(super) fn average_ranks(values: &[(f64, usize)]) -> Vec<f64> {
    let mut v = values.to_vec();
    v.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    let n = v.len();
    let mut ranks = vec![0.0; n];
    let mut i = 0;
    while i < n {
        let mut j = i + 1;
        while j < n && v[j].0 == v[i].0 {
            j += 1;
        }
        let start = i as f64 + 1.0;
        let end = j as f64;
        let avg = (start + end) / 2.0;
        for k in i..j {
            ranks[v[k].1] = avg;
        }
        i = j;
    }
    ranks
}

pub(super) fn tie_correction(counts: &[usize], n: usize) -> f64 {
    if n < 2 {
        return 1.0;
    }
    let denom = (n as f64).powi(3) - n as f64;
    if denom <= 0.0 {
        return 1.0;
    }
    let sum = counts
        .iter()
        .filter(|&&t| t > 1)
        .map(|&t| {
            let tf = t as f64;
            tf * tf * tf - tf
        })
        .sum::<f64>();
    1.0 - sum / denom
}

pub(super) fn tie_group_counts(sorted_values: &[f64]) -> Vec<usize> {
    let mut counts = Vec::new();
    let mut i = 0;
    while i < sorted_values.len() {
        let mut j = i + 1;
        while j < sorted_values.len() && sorted_values[j] == sorted_values[i] {
            j += 1;
        }
        counts.push(j - i);
        i = j;
    }
    counts
}
