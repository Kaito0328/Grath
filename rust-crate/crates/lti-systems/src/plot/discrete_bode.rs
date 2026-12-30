use super::*;

/// 複数系列・任意軸モード対応（離散系）
pub(crate) fn save_bode_svg_discrete_multi(
    series: &[(&DiscreteTransferFunction, &str)],
    path: &str,
    width: u32,
    height: u32,
    opts: &DiscreteBodeOptions,
) -> Result<()> {
    let mut f = File::create(path)?;
    write_bode_svg_discrete_multi(series, &mut f, width, height, opts)
}

/// Bode（離散）複数系列を任意のライターへ出力
pub(crate) fn write_bode_svg_discrete_multi(
    series: &[(&DiscreteTransferFunction, &str)],
    f: &mut dyn Write,
    width: u32,
    height: u32,
    opts: &DiscreteBodeOptions,
) -> Result<()> {
    assert!(opts.n_points >= 2, "n_points must be >= 2");
    let w_all = width as f64;
    let h_all = height as f64;
    let h_each = (h_all / 2.0).floor();

    writeln!(f, "<svg xmlns='http://www.w3.org/2000/svg' width='{width}' height='{height}' viewBox='0 0 {width} {height}'>")?;
    writeln!(f, "<rect width='100%' height='100%' fill='white' />")?;

    // サンプリング x と評価方法
    let mut x_vals: Vec<f64> = Vec::with_capacity(opts.n_points);
    let fs_ref = series
        .first()
        .map(|(tf, _)| tf.sample_rate())
        .unwrap_or(1.0);
    match opts.x_axis {
        DiscreteXAxis::Hz => {
            let fs = fs_ref;
            let f_min = opts
                .f_min_hz
                .unwrap_or_else(|| (fs / 2.0) / 10_000.0)
                .max(1e-9);
            let f_max = opts.f_max_hz.unwrap_or(fs / 2.0).max(f_min * 10.0);
            for i in 0..opts.n_points {
                let t = i as f64 / (opts.n_points - 1) as f64;
                let lf = (f_min.ln() * (1.0 - t)) + (f_max.ln() * t);
                x_vals.push(lf.exp());
            }
        }
        DiscreteXAxis::Radian => {
            let w_min = opts.w_min.unwrap_or(1e-3);
            let w_max = opts.w_max.unwrap_or(std::f64::consts::PI);
            for i in 0..opts.n_points {
                let t = i as f64 / (opts.n_points - 1) as f64;
                x_vals.push(w_min * (1.0 - t) + w_max * t);
            }
        }
        DiscreteXAxis::Normalized => {
            let nmin = opts.norm_min.unwrap_or(1e-4);
            let nmax = opts.norm_max.unwrap_or(0.5);
            for i in 0..opts.n_points {
                let t = i as f64 / (opts.n_points - 1) as f64;
                x_vals.push(nmin * (1.0 - t) + nmax * t);
            }
        }
    }

    // 各系列の周波数応答を評価
    let mut mag_series: Vec<Vec<f64>> = Vec::with_capacity(series.len());
    let mut ph_series: Vec<Vec<f64>> = Vec::with_capacity(series.len());
    for (tf, _label) in series.iter() {
        let mut mags = Vec::with_capacity(opts.n_points);
        let mut phs = Vec::with_capacity(opts.n_points);
        for &x in x_vals.iter() {
            let h = match opts.x_axis {
                DiscreteXAxis::Hz => {
                    let omega = 2.0 * std::f64::consts::PI * x / tf.sample_rate();
                    let z = Complex::from_polar(1.0, omega);
                    tf.eval_z(z)
                }
                DiscreteXAxis::Radian => {
                    let z = Complex::from_polar(1.0, x);
                    tf.eval_z(z)
                }
                DiscreteXAxis::Normalized => {
                    let omega = 2.0 * std::f64::consts::PI * x; // cycles/sample -> rad/sample
                    let z = Complex::from_polar(1.0, omega);
                    tf.eval_z(z)
                }
            };
            let m = h.norm();
            let db = if m > 0.0 { 20.0 * m.log10() } else { -160.0 };
            mags.push(db);
            phs.push(h.arg().to_degrees());
        }
        if opts.unwrap_phase {
            phs = unwrap_phase_deg(&phs);
        }
        mag_series.push(mags);
        ph_series.push(phs);
    }

    // 上段: 振幅(dB)
    match opts.x_axis {
        DiscreteXAxis::Hz => {
            let series_refs: Vec<(&[f64], &str, &str)> = mag_series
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
                &x_vals,
                &series_refs,
                "Frequency (Hz)",
                "Magnitude (dB)",
                opts.mag_db_range,
                opts.legend,
            )?;
        }
        _ => {
            let xlabel = match opts.x_axis {
                DiscreteXAxis::Radian => "Frequency (rad/sample)",
                DiscreteXAxis::Normalized => "Normalized frequency (cycles/sample)",
                DiscreteXAxis::Hz => unreachable!(),
            };
            let series_refs: Vec<(&[f64], &str, &str)> = mag_series
                .iter()
                .zip(series.iter())
                .enumerate()
                .map(|(i, (ys, (_tf, label)))| (ys.as_slice(), *label, COLORS[i % COLORS.len()]))
                .collect();
            draw_linearx_series_multi(
                f,
                0.0,
                0.0,
                w_all,
                h_each,
                &x_vals,
                &series_refs,
                xlabel,
                "Magnitude (dB)",
                opts.mag_db_range,
                opts.legend,
            )?;
        }
    }

    // 下段: 位相(deg)
    match opts.x_axis {
        DiscreteXAxis::Hz => {
            let series_refs: Vec<(&[f64], &str, &str)> = ph_series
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
                &x_vals,
                &series_refs,
                "Frequency (Hz)",
                "Phase (deg)",
                opts.phase_deg_range,
                false, // 位相パネルでは凡例は省略
            )?;
        }
        _ => {
            let xlabel = match opts.x_axis {
                DiscreteXAxis::Radian => "Frequency (rad/sample)",
                DiscreteXAxis::Normalized => "Normalized frequency (cycles/sample)",
                DiscreteXAxis::Hz => unreachable!(),
            };
            let series_refs: Vec<(&[f64], &str, &str)> = ph_series
                .iter()
                .zip(series.iter())
                .enumerate()
                .map(|(i, (ys, (_tf, label)))| (ys.as_slice(), *label, COLORS[i % COLORS.len()]))
                .collect();
            draw_linearx_series_multi(
                f,
                0.0,
                h_each,
                w_all,
                h_each,
                &x_vals,
                &series_refs,
                xlabel,
                "Phase (deg)",
                opts.phase_deg_range,
                false,
            )?;
        }
    }

    writeln!(f, "</svg>")?;
    Ok(())
}
