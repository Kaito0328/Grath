/// Nyquist プロット設定（離散系）
#[derive(Clone, Debug)]
pub struct DiscreteNyquistOptions {
    pub n_points: usize,
    pub theta_min: f64, // rad
    pub theta_max: f64, // rad
    pub legend: bool,
    pub real_range: Option<(f64, f64)>,
    pub imag_range: Option<(f64, f64)>,
    pub show_minus_one: bool,
    pub title: Option<String>,
    pub x_label: Option<String>,
    pub y_label: Option<String>,
}

impl Default for DiscreteNyquistOptions {
    fn default() -> Self {
        Self {
            n_points: 512,
            theta_min: -std::f64::consts::PI,
            theta_max: std::f64::consts::PI,
            legend: true,
            real_range: None,
            imag_range: None,
            show_minus_one: true,
            title: Some("Nyquist (Discrete)".to_string()),
            x_label: Some("Re".to_string()),
            y_label: Some("Im".to_string()),
        }
    }
}

/// Nyquist プロット設定（連続系）
#[derive(Clone, Debug)]
pub struct ContinuousNyquistOptions {
    pub n_points: usize,
    pub f_min_hz: f64,
    pub f_max_hz: f64,
    pub legend: bool,
    pub real_range: Option<(f64, f64)>,
    pub imag_range: Option<(f64, f64)>,
    pub log_freq: bool,
    pub show_minus_one: bool,
    pub title: Option<String>,
    pub x_label: Option<String>,
    pub y_label: Option<String>,
}

impl Default for ContinuousNyquistOptions {
    fn default() -> Self {
        Self {
            n_points: 512,
            f_min_hz: 1e-2,
            f_max_hz: 1e3,
            legend: true,
            real_range: None,
            imag_range: None,
            log_freq: true,
            show_minus_one: true,
            title: Some("Nyquist (Continuous)".to_string()),
            x_label: Some("Re".to_string()),
            y_label: Some("Im".to_string()),
        }
    }
}

/// 位相アンラップ（度）: 連続に近い系列へ 360 度単位で補正
pub(super) fn unwrap_phase_deg(ph: &[f64]) -> Vec<f64> {
    if ph.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(ph.len());
    let mut offset = 0.0_f64;
    let mut prev = ph[0];
    out.push(prev);
    for &p in ph.iter().skip(1) {
        let mut d = p - prev;
        while d > 180.0 {
            offset -= 360.0;
            d -= 360.0;
        }
        while d < -180.0 {
            offset += 360.0;
            d += 360.0;
        }
        out.push(p + offset);
        prev = p;
    }
    out
}

/// X 軸モード（離散系）
#[derive(Clone, Copy, Debug)]
pub enum DiscreteXAxis {
    /// 周波数 [Hz]（対数軸）
    Hz,
    /// 正規化角周波数 [rad/sample]（線形軸, 0..π）
    Radian,
    /// 正規化周波数 [cycles/sample]（線形軸, 0..0.5）
    Normalized,
}

/// Bode プロット設定（離散系）
#[derive(Clone, Debug)]
pub struct DiscreteBodeOptions {
    pub n_points: usize,
    pub x_axis: DiscreteXAxis,
    /// 位相アンラップ
    pub unwrap_phase: bool,
    /// |H| の dB 範囲（未指定なら自動）
    pub mag_db_range: Option<(f64, f64)>,
    /// 位相[deg] 範囲（未指定なら自動）
    pub phase_deg_range: Option<(f64, f64)>,
    /// 凡例の表示
    pub legend: bool,
    /// x 軸範囲（Hz のときのみ有効）
    pub f_min_hz: Option<f64>,
    pub f_max_hz: Option<f64>,
    /// x 軸範囲（Radian のときのみ有効）
    pub w_min: Option<f64>,
    pub w_max: Option<f64>,
    /// x 軸範囲（Normalized のときのみ有効, cycles/sample）
    pub norm_min: Option<f64>,
    pub norm_max: Option<f64>,
}

impl Default for DiscreteBodeOptions {
    fn default() -> Self {
        Self {
            n_points: 512,
            x_axis: DiscreteXAxis::Hz,
            unwrap_phase: true,
            mag_db_range: None,
            phase_deg_range: None,
            legend: true,
            f_min_hz: None,
            f_max_hz: None,
            w_min: None,
            w_max: None,
            norm_min: None,
            norm_max: None,
        }
    }
}

/// Bode プロット設定（連続系）
#[derive(Clone, Debug)]
pub struct ContinuousBodeOptions {
    pub n_points: usize,
    pub unwrap_phase: bool,
    pub mag_db_range: Option<(f64, f64)>,
    pub phase_deg_range: Option<(f64, f64)>,
    pub legend: bool,
    pub f_min_hz: f64,
    pub f_max_hz: f64,
}

impl Default for ContinuousBodeOptions {
    fn default() -> Self {
        Self {
            n_points: 512,
            unwrap_phase: true,
            mag_db_range: None,
            phase_deg_range: None,
            legend: true,
            f_min_hz: 1e-2,
            f_max_hz: 1e3,
        }
    }
}
