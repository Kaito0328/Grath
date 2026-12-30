use super::*;

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_complex_series_multi(
    f: &mut dyn Write,
    x0: f64,
    y0: f64,
    w: f64,
    h: f64,
    series: &[(&[f64], &[f64], &str, &str)], // (re[], im[], label, color)
    x_label: &str,
    y_label: &str,
    real_range: Option<(f64, f64)>,
    imag_range: Option<(f64, f64)>,
    show_legend: bool,
    show_minus_one: bool,
) -> Result<()> {
    let margin_l = 56.0;
    let margin_r = 20.0;
    let margin_t = 18.0;
    let margin_b = 36.0;
    let plot_w = (w - margin_l - margin_r).max(1.0);
    let plot_h = (h - margin_t - margin_b).max(1.0);
    let origin_x = x0 + margin_l;
    let origin_y = y0 + margin_t;

    // ranges
    let mut min_re = real_range.map(|r| r.0).unwrap_or(f64::INFINITY);
    let mut max_re = real_range.map(|r| r.1).unwrap_or(f64::NEG_INFINITY);
    let mut min_im = imag_range.map(|r| r.0).unwrap_or(f64::INFINITY);
    let mut max_im = imag_range.map(|r| r.1).unwrap_or(f64::NEG_INFINITY);
    if real_range.is_none() || imag_range.is_none() {
        for (re, im, _label, _color) in series.iter() {
            for (&x, &y) in re.iter().zip(im.iter()) {
                if x.is_finite() {
                    min_re = min_re.min(x);
                    max_re = max_re.max(x);
                }
                if y.is_finite() {
                    min_im = min_im.min(y);
                    max_im = max_im.max(y);
                }
            }
        }
    }
    if !min_re.is_finite() || !max_re.is_finite() || min_re == max_re {
        min_re = -1.0;
        max_re = 1.0;
    }
    if !min_im.is_finite() || !max_im.is_finite() || min_im == max_im {
        min_im = -1.0;
        max_im = 1.0;
    }

    writeln!(f, "<g transform='translate({origin_x},{origin_y})'>")?;
    writeln!(f, "<rect x='0' y='0' width='{plot_w}' height='{plot_h}' fill='none' stroke='#888' stroke-width='1.5' />")?;

    let text_color = "#333";
    let grid_color = "#eee";
    let axis_color = "#bbb";
    let n_ticks = 5;

    // grid and ticks (Y)
    for i in 0..n_ticks {
        let t = i as f64 / (n_ticks - 1) as f64;
        let vy = min_im * (1.0 - t) + max_im * t;
        let y_pix = (1.0 - (vy - min_im) / (max_im - min_im)) * plot_h;
        writeln!(
            f,
            "<line x1='0' y1='{y_pix:.1}' x2='{plot_w:.1}' y2='{y_pix:.1}' stroke='{grid_color}' />",
        )?;
        writeln!(f, "<text x='-6' y='{y_pix:.1}' font-size='10' fill='{text_color}' text-anchor='end' dominant-baseline='middle'>{vy:.3}</text>")?;
    }

    // grid and ticks (X)
    for i in 0..n_ticks {
        let t = i as f64 / (n_ticks - 1) as f64;
        let vx = min_re * (1.0 - t) + max_re * t;
        let x_pix = (vx - min_re) / (max_re - min_re) * plot_w;
        writeln!(
            f,
            "<line x1='{x_pix:.1}' y1='0' x2='{x_pix:.1}' y2='{plot_h:.1}' stroke='{grid_color}' />",
        )?;
        writeln!(f, "<text x='{x_pix:.1}' y='{plot_h:.1}' dy='14' font-size='10' fill='{text_color}' text-anchor='middle'>{vx:.3}</text>")?;
    }

    // draw axes at 0 if visible
    if min_re <= 0.0 && 0.0 <= max_re {
        let x0_pix = (0.0 - min_re) / (max_re - min_re) * plot_w;
        writeln!(f, "<line x1='{x0_pix:.1}' y1='0' x2='{x0_pix:.1}' y2='{plot_h:.1}' stroke='{axis_color}' />")?;
    }
    if min_im <= 0.0 && 0.0 <= max_im {
        let y0_pix = (1.0 - (0.0 - min_im) / (max_im - min_im)) * plot_h;
        writeln!(f, "<line x1='0' y1='{y0_pix:.1}' x2='{plot_w:.1}' y2='{y0_pix:.1}' stroke='{axis_color}' />")?;
    }

    // data polylines
    for (idx, (re, im, _label, color)) in series.iter().enumerate() {
        let color = if !color.is_empty() {
            *color
        } else {
            COLORS[idx % COLORS.len()]
        };
        write!(
            f,
            "<polyline fill='none' stroke='{color}' stroke-width='1.4' points='"
        )?;
        for (&xr, &yi) in re.iter().zip(im.iter()) {
            let tx = (xr - min_re) / (max_re - min_re);
            let x_pix = tx * plot_w;
            let ty = (yi - min_im) / (max_im - min_im);
            let y_pix = (1.0 - ty) * plot_h;
            write!(f, "{x_pix:.2},{y_pix:.2} ")?;
        }
        writeln!(f, "' />")?;
    }

    // -1+0j mark
    if show_minus_one && (min_re <= -1.0 && -1.0 <= max_re) && (min_im <= 0.0 && 0.0 <= max_im) {
        let x_pix = (-1.0 - min_re) / (max_re - min_re) * plot_w;
        let y_pix = (1.0 - (0.0 - min_im) / (max_im - min_im)) * plot_h;
        writeln!(f, "<circle cx='{x_pix:.1}' cy='{y_pix:.1}' r='3' fill='none' stroke='#d62728' stroke-width='1.4' />")?;
        writeln!(f, "<text x='{x_pix:.1}' y='{y_pix:.1}' dx='6' dy='-4' font-size='10' fill='{text_color}'>-1</text>")?;
    }

    // legend (optional, top-right)
    if show_legend && !series.is_empty() {
        let items: Vec<(&str, &str)> = series
            .iter()
            .enumerate()
            .map(|(i, (_re, _im, label, color))| {
                let color = if !color.is_empty() {
                    *color
                } else {
                    COLORS[i % COLORS.len()]
                };
                (*label, color)
            })
            .collect();
        draw_legend(f, plot_w, 0.0, &items)?;
    }

    // labels
    writeln!(f, "<text x='{:.1}' y='{:.1}' font-size='11' fill='{text_color}' text-anchor='middle'>{}</text>", plot_w / 2.0, plot_h + 28.0, x_label)?;
    writeln!(
        f,
        "<text x='{:.1}' y='-8' font-size='11' fill='{text_color}' text-anchor='start'>{}</text>",
        0.0, y_label
    )?;

    writeln!(f, "</g>")?;
    Ok(())
}
