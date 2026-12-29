//! Single hidden layer classifier. Each neuron's bias follows its input weights.
use common::prelude::GrathCrateApi;
pub struct MachineLearningApi;
pub mod prelude {
    pub use super::MachineLearningApi;
}
impl GrathCrateApi for MachineLearningApi {
    const CRATE_NAME: &'static str = "machine-learning";
}

fn validate(w: &[f64], x: &[f64], d: usize, h: usize, c: usize) -> Result<(), String> {
    if !(1..=4096).contains(&d)
        || !(1..=512).contains(&h)
        || !(2..=256).contains(&c)
        || x.is_empty()
        || x.len() % d != 0
        || w.len() != (d + 1) * h + (h + 1) * c
        || w.iter().chain(x).any(|v| !v.is_finite())
    {
        return Err("Invalid network shape or values".into());
    }
    Ok(())
}
fn forward(w: &[f64], x: &[f64], hidden: &mut [f64], out: &mut [f64]) {
    let (a, b) = w.split_at((x.len() + 1) * hidden.len());
    let affine = |row: &[f64], input: &[f64]| {
        row[input.len()] + row.iter().zip(input).map(|(w, x)| w * x).sum::<f64>()
    };
    for (z, row) in hidden.iter_mut().zip(a.chunks_exact(x.len() + 1)) {
        *z = affine(row, x).tanh();
    }
    for (p, row) in out.iter_mut().zip(b.chunks_exact(hidden.len() + 1)) {
        *p = affine(row, hidden);
    }
    let max = out.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    for p in &mut *out {
        *p = (*p - max).exp();
    }
    let sum = out.iter().sum::<f64>();
    for p in out {
        *p /= sum;
    }
}
impl MachineLearningApi {
    pub fn predict_classes(
        weights: Vec<f64>,
        features: Vec<f64>,
        width: usize,
        hidden: usize,
        classes: usize,
    ) -> Result<Vec<f64>, String> {
        validate(&weights, &features, width, hidden, classes)?;
        let len = (features.len() / width)
            .checked_mul(classes)
            .filter(|n| *n <= 16_000_000)
            .ok_or("Output too large")?;
        let mut result = vec![0.; len];
        let mut z = vec![0.; hidden];
        for (x, out) in features
            .chunks_exact(width)
            .zip(result.chunks_exact_mut(classes))
        {
            forward(&weights, x, &mut z, out);
        }
        if result.iter().any(|v| !v.is_finite()) {
            return Err("Non-finite predictions".into());
        }
        Ok(result)
    }
    pub fn train_epoch(
        weights: Vec<f64>,
        features: Vec<f64>,
        labels: Vec<f64>,
        width: usize,
        hidden: usize,
        classes: usize,
        rate: f64,
    ) -> Result<Vec<f64>, String> {
        validate(&weights, &features, width, hidden, classes)?;
        if labels.len() != features.len() / width
            || labels
                .iter()
                .any(|v| v.fract() != 0. || *v < 0. || *v >= classes as f64)
            || !(rate > 0. && rate <= 1.)
        {
            return Err("Invalid labels or learning rate".into());
        }
        let mut w = weights;
        let mut z = vec![0.; hidden];
        let mut delta = vec![0.; hidden];
        let mut out = vec![0.; classes];
        for (x, y) in features.chunks_exact(width).zip(labels) {
            forward(&w, x, &mut z, &mut out);
            out[y as usize] -= 1.;
            delta.fill(0.);
            let (a, b) = w.split_at_mut((width + 1) * hidden);
            for (row, &grad) in b.chunks_exact_mut(hidden + 1).zip(&out) {
                for j in 0..hidden {
                    delta[j] += row[j] * grad;
                    row[j] -= rate * grad * z[j];
                }
                row[hidden] -= rate * grad;
            }
            for (j, row) in a.chunks_exact_mut(width + 1).enumerate() {
                let step = rate * delta[j] * (1. - z[j] * z[j]);
                for (v, x) in row.iter_mut().zip(x) {
                    *v -= step * x;
                }
                row[width] -= step;
            }
        }
        if w.iter().any(|v| !v.is_finite()) {
            return Err("Training diverged".into());
        }
        Ok(w)
    }
}
