use super::*;

/// Nyquist（離散）複数系列
pub(crate) fn save_nyquist_svg_discrete_multi(
    series: &[(&DiscreteTransferFunction, &str)],
    path: &str,
    width: u32,
    height: u32,
    opts: &crate::plot::DiscreteNyquistOptions,
) -> Result<()> {
    let mut file = File::create(path)?;
    write_nyquist_svg_discrete_multi(series, &mut file, width, height, opts)
}

/// Nyquist（離散）複数系列を任意のライターへ出力
pub(crate) fn write_nyquist_svg_discrete_multi(
    series: &[(&DiscreteTransferFunction, &str)],
    file: &mut dyn Write,
    width: u32,
    height: u32,
    opts: &crate::plot::DiscreteNyquistOptions,
) -> Result<()> {
    writeln!(
        file,
        "<svg xmlns='http://www.w3.org/2000/svg' width='{width}' height='{height}'>"
    )?;
    // background
    writeln!(
        file,
        "<rect x='0' y='0' width='{width}' height='{height}' fill='#ffffff' />"
    )?;
    if let Some(title) = &opts.title {
        let cx = (width as f64) / 2.0;
        writeln!(file, "<text x='{cx:.1}' y='16' font-size='14' fill='#333' text-anchor='middle'>{title}</text>")?;
    }

    let mut re_series: Vec<Vec<f64>> = Vec::with_capacity(series.len());
    let mut im_series: Vec<Vec<f64>> = Vec::with_capacity(series.len());
    for (tf, _label) in series.iter() {
        let n = opts.n_points.max(2);
        let mut re = Vec::with_capacity(n);
        let mut im = Vec::with_capacity(n);
        for k in 0..n {
            let t = k as f64 / (n - 1) as f64;
            let theta = opts.theta_min * (1.0 - t) + opts.theta_max * t;
            let z = Complex::from_polar(1.0, theta);
            let h = tf.eval_z(z);
            re.push(h.re);
            im.push(h.im);
        }
        re_series.push(re);
        im_series.push(im);
    }

    let packed: Vec<(&[f64], &[f64], &str, &str)> = series
        .iter()
        .enumerate()
        .map(|(i, (_tf, label))| {
            let color = COLORS[i % COLORS.len()];
            (
                re_series[i].as_slice(),
                im_series[i].as_slice(),
                *label,
                color,
            )
        })
        .collect();

    let x_label = opts.x_label.as_deref().unwrap_or("Re");
    let y_label = opts.y_label.as_deref().unwrap_or("Im");
    draw_complex_series_multi(
        file,
        0.0,
        if opts.title.is_some() { 10.0 } else { 0.0 },
        width as f64,
        height as f64,
        &packed,
        x_label,
        y_label,
        opts.real_range,
        opts.imag_range,
        opts.legend,
        opts.show_minus_one,
    )?;

    writeln!(file, "</svg>")?;
    Ok(())
}

/// Nyquist（連続）複数系列
pub(crate) fn save_nyquist_svg_continuous_multi(
    series: &[(&ContinuousTransferFunction, &str)],
    path: &str,
    width: u32,
    height: u32,
    opts: &crate::plot::ContinuousNyquistOptions,
) -> Result<()> {
    let mut file = File::create(path)?;
    write_nyquist_svg_continuous_multi(series, &mut file, width, height, opts)
}

/// Nyquist（連続）複数系列を任意のライターへ出力
pub(crate) fn write_nyquist_svg_continuous_multi(
    series: &[(&ContinuousTransferFunction, &str)],
    file: &mut dyn Write,
    width: u32,
    height: u32,
    opts: &crate::plot::ContinuousNyquistOptions,
) -> Result<()> {
    writeln!(
        file,
        "<svg xmlns='http://www.w3.org/2000/svg' width='{width}' height='{height}'>"
    )?;
    // background
    writeln!(
        file,
        "<rect x='0' y='0' width='{width}' height='{height}' fill='#ffffff' />"
    )?;
    if let Some(title) = &opts.title {
        let cx = (width as f64) / 2.0;
        writeln!(file, "<text x='{cx:.1}' y='16' font-size='14' fill='#333' text-anchor='middle'>{title}</text>")?;
    }

    let mut re_series: Vec<Vec<f64>> = Vec::with_capacity(series.len());
    let mut im_series: Vec<Vec<f64>> = Vec::with_capacity(series.len());
    for (tf, _label) in series.iter() {
        let n = opts.n_points.max(2);
        let mut re = Vec::with_capacity(n);
        let mut im = Vec::with_capacity(n);
        for k in 0..n {
            let t = if n == 1 {
                0.0
            } else {
                k as f64 / (n - 1) as f64
            };
            let f_hz = if opts.log_freq {
                let lo = opts.f_min_hz.max(1e-12).log10();
                let hi = opts.f_max_hz.max(opts.f_min_hz.max(1e-12) * 10.0).log10();
                10f64.powf(lo * (1.0 - t) + hi * t)
            } else {
                opts.f_min_hz * (1.0 - t) + opts.f_max_hz * t
            };
            let omega = 2.0 * std::f64::consts::PI * f_hz;
            let s = Complex::new(0.0, omega);
            let g = tf.eval_s(s);
            re.push(g.re);
            im.push(g.im);
        }
        re_series.push(re);
        im_series.push(im);
    }

    let packed: Vec<(&[f64], &[f64], &str, &str)> = series
        .iter()
        .enumerate()
        .map(|(i, (_tf, label))| {
            let color = COLORS[i % COLORS.len()];
            (
                re_series[i].as_slice(),
                im_series[i].as_slice(),
                *label,
                color,
            )
        })
        .collect();

    let x_label = opts.x_label.as_deref().unwrap_or("Re");
    let y_label = opts.y_label.as_deref().unwrap_or("Im");
    draw_complex_series_multi(
        file,
        0.0,
        if opts.title.is_some() { 10.0 } else { 0.0 },
        width as f64,
        height as f64,
        &packed,
        x_label,
        y_label,
        opts.real_range,
        opts.imag_range,
        opts.legend,
        opts.show_minus_one,
    )?;

    writeln!(file, "</svg>")?;
    Ok(())
}

// ===== SVG を String で取得する高レベル API =====
