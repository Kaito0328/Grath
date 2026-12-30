use super::*;

impl StatisticsApi {
    pub fn sample_normal(mean: f64, std: f64, n: usize) -> Result<String> {
        let mut rng = rand::thread_rng();
        let mut dist = crate::Normal::new(mean, std)?;
        let samples: Vec<f64> = (0..n)
            .map(|_| ContDist::sample(&mut dist, &mut rng))
            .collect();
        to_json(&samples)
    }

    pub fn sample_t(df: f64, n: usize) -> Result<String> {
        let mut rng = rand::thread_rng();
        let mut dist = crate::T::new(df as usize)?;
        let samples: Vec<f64> = (0..n)
            .map(|_| ContDist::sample(&mut dist, &mut rng))
            .collect();
        to_json(&samples)
    }

    pub fn sample_chisq(df: f64, n: usize) -> Result<String> {
        let mut rng = rand::thread_rng();
        let mut dist = crate::ChiSquare::new(df as usize)?;
        let samples: Vec<f64> = (0..n)
            .map(|_| ContDist::sample(&mut dist, &mut rng))
            .collect();
        to_json(&samples)
    }

    pub fn sample_f(df1: f64, df2: f64, n: usize) -> Result<String> {
        let mut rng = rand::thread_rng();
        let mut dist = crate::F::new(df1 as usize, df2 as usize)?;
        let samples: Vec<f64> = (0..n)
            .map(|_| ContDist::sample(&mut dist, &mut rng))
            .collect();
        to_json(&samples)
    }

    pub fn sample_binomial(n_trials: u64, p: f64, n_samples: usize) -> Result<String> {
        let mut rng = rand::thread_rng();
        let dist = crate::Binomial::new(n_trials, p)?;
        let samples: Vec<f64> = (0..n_samples)
            .map(|_| DiscDist::sample(&dist, &mut rng) as f64)
            .collect();
        to_json(&samples)
    }

    pub fn sample_poisson(lambda: f64, n: usize) -> Result<String> {
        let mut rng = rand::thread_rng();
        let dist = crate::Poisson::new(lambda)?;
        let samples: Vec<f64> = (0..n)
            .map(|_| DiscDist::sample(&dist, &mut rng) as f64)
            .collect();
        to_json(&samples)
    }

    // --- Noise utilities ---

    pub fn add_gaussian_noise(data_csv: String, std: f64) -> Result<String> {
        let mut data = parse_csv(&data_csv)?;
        let mut rng = rand::thread_rng();
        let mut dist = crate::Normal::new(0.0, std)?;
        for v in data.iter_mut() {
            *v += ContDist::sample(&mut dist, &mut rng);
        }
        to_json(&data)
    }

    pub fn add_outliers(
        data_csv: String,
        count: usize,
        min_val: f64,
        max_val: f64,
    ) -> Result<String> {
        let mut data = parse_csv(&data_csv)?;
        let mut rng = rand::thread_rng();
        for _ in 0..count {
            let val = rng.gen_range(min_val..=max_val);
            let idx = rng.gen_range(0..data.len().max(1));
            if idx < data.len() {
                data[idx] = val;
            }
        }
        to_json(&data)
    }

    // --- SVG plots ---

    pub fn get_normal_pdf_svg(mean: f64, std: f64, width: u32, height: u32) -> Result<String> {
        let dist = crate::Normal::new(mean, std)?;
        let opts = plot::SvgOptions {
            x_range: Some((-4.0 * std + mean, 4.0 * std + mean)),
            ..Default::default()
        };
        Ok(plot::svg_continuous_pdf_with(&dist, width, height, &opts))
    }

    pub fn get_t_pdf_svg(df: f64, width: u32, height: u32) -> Result<String> {
        let dist = crate::T::new(df as usize)?;
        let opts = plot::SvgOptions {
            x_range: Some((-4.0, 4.0)),
            ..Default::default()
        };
        Ok(plot::svg_continuous_pdf_with(&dist, width, height, &opts))
    }

    pub fn get_chisq_pdf_svg(df: f64, width: u32, height: u32) -> Result<String> {
        let dist = crate::ChiSquare::new(df as usize)?;
        let opts = plot::SvgOptions {
            x_range: Some((0.0, df + 4.0 * df.sqrt())),
            ..Default::default()
        };
        Ok(plot::svg_continuous_pdf_with(&dist, width, height, &opts))
    }

    pub fn get_f_pdf_svg(df1: f64, df2: f64, width: u32, height: u32) -> Result<String> {
        let dist = crate::F::new(df1 as usize, df2 as usize)?;
        let opts = plot::SvgOptions {
            x_range: Some((0.0, 5.0)),
            ..Default::default()
        };
        Ok(plot::svg_continuous_pdf_with(&dist, width, height, &opts))
    }

    pub fn get_binomial_pmf_svg(n: u64, p: f64, width: u32, height: u32) -> Result<String> {
        let dist = crate::Binomial::new(n, p)?;
        Ok(plot::svg_discrete_pmf(&dist, width, height))
    }

    pub fn get_poisson_pmf_svg(lambda: f64, width: u32, height: u32) -> Result<String> {
        let dist = crate::Poisson::new(lambda)?;
        Ok(plot::svg_discrete_pmf(&dist, width, height))
    }
}
