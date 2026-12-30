use super::*;

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_logx_series_multi(
    f: &mut dyn Write,
    x0: f64,
    y0: f64,
    w: f64,
    h: f64,
    x_hz: &[f64],
    series: &[(&[f64], &str, &str)], // (y, label, color)
    x_label: &str,
    y_label: &str,
    y_range: Option<(f64, f64)>,
    show_legend: bool,
) -> Result<()> {
    let margin_l = 56.0;
    let margin_r = 20.0;
    let margin_t = 18.0;
    let margin_b = 36.0;
    let plot_w = (w - margin_l - margin_r).max(1.0);
    let plot_h = (h - margin_t - margin_b).max(1.0);
    let origin_x = x0 + margin_l;
    let origin_y = y0 + margin_t;

    // y 範囲
    let (mut min_y, mut max_y) = if let Some(r) = y_range {
        r
    } else {
        (f64::INFINITY, f64::NEG_INFINITY)
    };
    if y_range.is_none() {
        for (ys, _, _) in series.iter() {
            for &v in ys.iter() {
                if v.is_finite() {
                    min_y = min_y.min(v);
                    max_y = max_y.max(v);
                }
            }
        }
    }
    if !min_y.is_finite() || !max_y.is_finite() || min_y == max_y {
        min_y = -1.0;
        max_y = 1.0;
    }

    // x 範囲（log10）
    let mut min_x = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    for &f_hz in x_hz.iter() {
        if f_hz > 0.0 {
            let lx = f_hz.log10();
            min_x = min_x.min(lx);
            max_x = max_x.max(lx);
        }
    }
    if !min_x.is_finite() || !max_x.is_finite() || min_x == max_x {
        min_x = 0.0;
        max_x = 1.0;
    }

    writeln!(f, "<g transform='translate({origin_x},{origin_y})'>")?;
    writeln!(f, "<rect x='0' y='0' width='{plot_w}' height='{plot_h}' fill='none' stroke='#888' stroke-width='1.5' />")?;

    // グリッド/目盛
    let text_color = "#333";
    let grid_color = "#eee";
    let n_ticks = 5;

    // Y ticks
    for i in 0..n_ticks {
        let t = i as f64 / (n_ticks - 1) as f64;
        let vy = min_y * (1.0 - t) + max_y * t;
        let y_pix = (1.0 - (vy - min_y) / (max_y - min_y)) * plot_h;
        writeln!(
            f,
            "<line x1='{:.1}' y1='{:.1}' x2='{:.1}' y2='{:.1}' stroke='{grid_color}' />",
            0.0, y_pix, plot_w, y_pix
        )?;
        writeln!(f, "<text x='{:.1}' y='{:.1}' font-size='10' fill='{text_color}' text-anchor='end' dominant-baseline='middle'>{:.3}</text>", -6.0, y_pix, vy)?;
    }

    // X ticks at decades
    let decade_min = min_x.floor() as i32;
    let decade_max = max_x.ceil() as i32;
    for d in decade_min..=decade_max {
        let lx = d as f64;
        let x_pix = (lx - min_x) / (max_x - min_x) * plot_w;
        writeln!(
            f,
            "<line x1='{x_pix:.1}' y1='0' x2='{x_pix:.1}' y2='{plot_h:.1}' stroke='{grid_color}' />"
        )?;
        let val = 10f64.powf(lx);
        writeln!(
            f,
            "<text x='{x_pix:.1}' y='{plot_h:.1}' dy='14' font-size='10' fill='{text_color}' text-anchor='middle'>{val:.3}</text>"
        )?;
    }

    // data polylines
    for (idx, (ys, _label, color)) in series.iter().enumerate() {
        let color = if !color.is_empty() {
            *color
        } else {
            COLORS[idx % COLORS.len()]
        };
        write!(
            f,
            "<polyline fill='none' stroke='{color}' stroke-width='1.4' points='"
        )?;
        for (&fx, &vy) in x_hz.iter().zip(ys.iter()) {
            if fx <= 0.0 {
                continue;
            }
            let lx = fx.log10();
            let tx = (lx - min_x) / (max_x - min_x);
            let x_pix = tx * plot_w;
            let clamped = vy.clamp(min_y, max_y);
            let ty = if max_y == min_y {
                0.5
            } else {
                (clamped - min_y) / (max_y - min_y)
            };
            let y_pix = (1.0 - ty) * plot_h;
            write!(f, "{x_pix:.2},{y_pix:.2} ")?;
        }
        writeln!(f, "' />")?;
    }

    // legend (optional, top-right)
    if show_legend && !series.is_empty() {
        let items: Vec<(&str, &str)> = series
            .iter()
            .enumerate()
            .map(|(i, (_ys, label, color))| {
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
