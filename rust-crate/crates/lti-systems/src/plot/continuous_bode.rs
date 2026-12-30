use super::*;

/// 複数系列対応（連続系）
pub(crate) fn save_bode_svg_continuous_multi(
    series: &[(&ContinuousTransferFunction, &str)],
    path: &str,
    width: u32,
    height: u32,
    opts: &ContinuousBodeOptions,
) -> Result<()> {
    let mut f = File::create(path)?;
    write_bode_svg_continuous_multi(series, &mut f, width, height, opts)
}

/// Bode（連続）複数系列を任意のライターへ出力
pub(crate) fn write_bode_svg_continuous_multi(
    series: &[(&ContinuousTransferFunction, &str)],
    f: &mut dyn Write,
    width: u32,
    height: u32,
    opts: &ContinuousBodeOptions,
) -> Result<()> {
    assert!(opts.n_points >= 2, "n_points must be >= 2");
    let f_min = opts.f_min_hz.max(1e-9);
    let f_max = opts.f_max_hz.max(f_min * 10.0);

    let mut freqs: Vec<f64> = Vec::with_capacity(opts.n_points);
    for i in 0..opts.n_points {
        let t = i as f64 / (opts.n_points - 1) as f64;
        let lf = (f_min.ln() * (1.0 - t)) + (f_max.ln() * t);
        freqs.push(lf.exp());
    }

    // evaluate
    let mut mag_series: Vec<Vec<f64>> = Vec::with_capacity(series.len());
    let mut ph_series: Vec<Vec<f64>> = Vec::with_capacity(series.len());
    for (tf, _label) in series.iter() {
        let mut mags = Vec::with_capacity(opts.n_points);
        let mut phs = Vec::with_capacity(opts.n_points);
        for &f_hz in freqs.iter() {
            let s = Complex::new(0.0, 2.0 * std::f64::consts::PI * f_hz);
            let h = tf.eval_s(s);
            let m = h.norm();
            mags.push(if m > 0.0 { 20.0 * m.log10() } else { -160.0 });
            phs.push(h.arg().to_degrees());
        }
        if opts.unwrap_phase {
            phs = unwrap_phase_deg(&phs);
        }
        mag_series.push(mags);
        ph_series.push(phs);
    }

    let w_all = width as f64;
    let h_all = height as f64;
    let h_each = (h_all / 2.0).floor();

    writeln!(f, "<svg xmlns='http://www.w3.org/2000/svg' width='{width}' height='{height}' viewBox='0 0 {width} {height}'>")?;
    writeln!(f, "<rect width='100%' height='100%' fill='white' />")?;

    // mag
    let mag_refs: Vec<(&[f64], &str, &str)> = mag_series
        .iter()
        .zip(series.iter())
        .enumerate()
        .map(|(i, (ys, (_tf, label)))| (ys.as_slice(), *label, COLORS[i % COLORS.len()]))
        .collect();
    draw_logx_series_multi(
        f,
        0.0,
        0.0,
        w_all,
        h_each,
        &freqs,
        &mag_refs,
        "Frequency (Hz)",
        "Magnitude (dB)",
        opts.mag_db_range,
        opts.legend,
    )?;

    // phase
    let ph_refs: Vec<(&[f64], &str, &str)> = ph_series
        .iter()
        .zip(series.iter())
        .enumerate()
        .map(|(i, (ys, (_tf, label)))| (ys.as_slice(), *label, COLORS[i % COLORS.len()]))
        .collect();
    draw_logx_series_multi(
        f,
        0.0,
        h_each,
        w_all,
        h_each,
        &freqs,
        &ph_refs,
        "Frequency (Hz)",
        "Phase (deg)",
        opts.phase_deg_range,
        false,
    )?;

    writeln!(f, "</svg>")?;
    Ok(())
}
