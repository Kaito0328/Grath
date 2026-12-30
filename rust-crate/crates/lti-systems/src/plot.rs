use crate::continuous::TransferFunction as ContinuousTransferFunction;
use crate::discrete::TransferFunction as DiscreteTransferFunction;
use crate::svg::xml_escape;
use num_complex::Complex;
use std::fs::File;
use std::io::{Result, Write};

// ===== Public free functions for in-memory SVG generation (browser-friendly) =====
/// Discrete TF: Bode SVG as String
pub fn discrete_bode_svg_string(
    tf: &crate::discrete::TransferFunction,
    width: u32,
    height: u32,
    opts: &crate::plot::DiscreteBodeOptions,
) -> String {
    let mut buf: Vec<u8> = Vec::with_capacity(32 * 1024);
    let _ = write_bode_svg_discrete_multi(&[(tf, "H(z)")], &mut buf, width, height, opts);
    String::from_utf8(buf).unwrap_or_default()
}

/// Discrete TF: Nyquist SVG as String
pub fn discrete_nyquist_svg_string(
    tf: &crate::discrete::TransferFunction,
    width: u32,
    height: u32,
    opts: &crate::plot::DiscreteNyquistOptions,
) -> String {
    let mut buf: Vec<u8> = Vec::with_capacity(32 * 1024);
    let _ = write_nyquist_svg_discrete_multi(&[(tf, "H(z)")], &mut buf, width, height, opts);
    String::from_utf8(buf).unwrap_or_default()
}

/// Discrete TF: Block feedback diagram SVG as String
pub fn discrete_block_feedback_svg_string(
    tf: &crate::discrete::TransferFunction,
    width: u32,
    height: u32,
    negative_feedback: bool,
    feedback_label: Option<&str>,
) -> String {
    let mut buf: Vec<u8> = Vec::with_capacity(8 * 1024);
    let g_label = format!("{}", tf.display());
    let _ = write_block_feedback_svg(
        &g_label,
        &mut buf,
        width,
        height,
        negative_feedback,
        feedback_label,
    );
    String::from_utf8(buf).unwrap_or_default()
}

/// Continuous TF: Bode SVG as String
pub fn continuous_bode_svg_string(
    tf: &crate::continuous::TransferFunction,
    width: u32,
    height: u32,
    opts: &crate::plot::ContinuousBodeOptions,
) -> String {
    let mut buf: Vec<u8> = Vec::with_capacity(32 * 1024);
    let _ = write_bode_svg_continuous_multi(&[(tf, "G(s)")], &mut buf, width, height, opts);
    String::from_utf8(buf).unwrap_or_default()
}

/// Continuous TF: Nyquist SVG as String
pub fn continuous_nyquist_svg_string(
    tf: &crate::continuous::TransferFunction,
    width: u32,
    height: u32,
    opts: &crate::plot::ContinuousNyquistOptions,
) -> String {
    let mut buf: Vec<u8> = Vec::with_capacity(32 * 1024);
    let _ = write_nyquist_svg_continuous_multi(&[(tf, "G(s)")], &mut buf, width, height, opts);
    String::from_utf8(buf).unwrap_or_default()
}

/// Continuous TF: Block feedback diagram SVG as String
pub fn continuous_block_feedback_svg_string(
    tf: &crate::continuous::TransferFunction,
    width: u32,
    height: u32,
    negative_feedback: bool,
    feedback_label: Option<&str>,
) -> String {
    let mut buf: Vec<u8> = Vec::with_capacity(8 * 1024);
    let g_label = format!("{}", tf.display());
    let _ = write_block_feedback_svg(
        &g_label,
        &mut buf,
        width,
        height,
        negative_feedback,
        feedback_label,
    );
    String::from_utf8(buf).unwrap_or_default()
}

/// 色パレット（可読性の高い 10 色）
const COLORS: [&str; 10] = [
    "#1f77b4", // blue
    "#ff7f0e", // orange
    "#2ca02c", // green
    "#d62728", // red
    "#9467bd", // purple
    "#8c564b", // brown
    "#e377c2", // pink
    "#7f7f7f", // gray
    "#bcbd22", // yellow-green
    "#17becf", // cyan
];

/// Bode プロット（振幅[dB]/位相[deg]）を SVG に保存する簡易関数。
/// - 周波数サンプルは 0..Nyquist(=fs/2) を対数スケールで配置
/// - `n_points` はサンプル数（>= 2 推奨）
/// - 軸・凡例・グリッドを簡易描画
pub(crate) fn save_bode_svg(
    tf: &DiscreteTransferFunction,
    path: &str,
    width: u32,
    height: u32,
    n_points: usize,
) -> Result<()> {
    // 互換 API: Hz 対数軸、凡例なし、アンラップありのデフォルト
    let opts = DiscreteBodeOptions {
        n_points: n_points.max(2),
        legend: false,
        x_axis: DiscreteXAxis::Hz,
        ..Default::default()
    };
    save_bode_svg_discrete_multi(&[(tf, "H(z)")], path, width, height, &opts)
}

/// 連続伝達関数用: Bode プロット（振幅[dB]/位相[deg]）を SVG に保存。
/// f_min_hz..f_max_hz を対数スケールでサンプリング。
pub(crate) fn save_bode_svg_continuous(
    tf: &ContinuousTransferFunction,
    path: &str,
    width: u32,
    height: u32,
    f_min_hz: f64,
    f_max_hz: f64,
    n_points: usize,
) -> Result<()> {
    let opts = ContinuousBodeOptions {
        n_points: n_points.max(2),
        f_min_hz,
        f_max_hz,
        legend: false,
        ..Default::default()
    };
    save_bode_svg_continuous_multi(&[(tf, "H(s)")], path, width, height, &opts)
}

fn draw_legend(f: &mut dyn Write, plot_w: f64, y_top: f64, items: &[(&str, &str)]) -> Result<()> {
    if items.is_empty() {
        return Ok(());
    }
    // 簡易幅推定: 1 文字 ~ 7px + 色線分 + マージン
    let max_label = items.iter().map(|(s, _)| s.len()).max().unwrap_or(1) as f64;
    let item_h = 16.0_f64;
    let pad = 8.0_f64;
    let swatch_w = 16.0_f64;
    let est_text_w = max_label * 7.0;
    let legend_w = swatch_w + 8.0 + est_text_w + pad * 2.0;
    let legend_h = items.len() as f64 * item_h + pad * 2.0;
    let x = (plot_w - legend_w - 6.0).max(0.0);
    let y = (y_top + 6.0).max(0.0);
    writeln!(f, "<g transform='translate({x},{y})'>")?;
    writeln!(f, "<rect x='0' y='0' width='{legend_w:.1}' height='{legend_h:.1}' fill='#ffffffcc' stroke='#666' />")?;
    for (i, (label, color)) in items.iter().enumerate() {
        let yy = pad + i as f64 * item_h + item_h * 0.5;
        writeln!(f, "<line x1='{:.1}' y1='{:.1}' x2='{:.1}' y2='{:.1}' stroke='{color}' stroke-width='2' />", pad, yy, pad + swatch_w, yy)?;
        writeln!(f, "<text x='{:.1}' y='{:.1}' font-size='11' fill='#222' dominant-baseline='middle'>{}</text>", pad + swatch_w + 6.0, yy, label)?;
    }
    writeln!(f, "</g>")?;
    Ok(())
}

mod feedback;
mod file;
use feedback::*;
mod options;
pub use options::*;
mod log_axis;
use log_axis::*;
mod linear_axis;
use linear_axis::*;
mod complex_plane;
use complex_plane::*;
mod discrete_bode;
pub(crate) use discrete_bode::*;
mod continuous_bode;
pub(crate) use continuous_bode::*;
mod nyquist;
pub(crate) use nyquist::*;
mod svg;
