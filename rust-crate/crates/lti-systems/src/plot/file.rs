use super::*;

impl DiscreteTransferFunction {
    /// Bode プロット（簡易版）: 既定の Hz 対数軸・アンラップONで `n_points` サンプル。
    pub fn plot_bode_svg_simple(
        &self,
        path: &str,
        width: u32,
        height: u32,
        n_points: usize,
    ) -> Result<()> {
        save_bode_svg(self, path, width, height, n_points)
    }

    /// Bode プロット（詳細オプション版）
    pub fn plot_bode_svg(
        &self,
        path: &str,
        width: u32,
        height: u32,
        opts: &crate::plot::DiscreteBodeOptions,
    ) -> Result<()> {
        save_bode_svg_discrete_multi(&[(self, "H(z)")], path, width, height, opts)
    }

    /// Bode プロット（複数系列）
    pub fn plot_bode_svg_multi(
        series: &[(&Self, &str)],
        path: &str,
        width: u32,
        height: u32,
        opts: &crate::plot::DiscreteBodeOptions,
    ) -> Result<()> {
        save_bode_svg_discrete_multi(series, path, width, height, opts)
    }

    /// Nyquist プロット（簡易版）: 角周波数 -π..π を `n_points` サンプル。
    pub fn plot_nyquist_svg_simple(
        &self,
        path: &str,
        width: u32,
        height: u32,
        n_points: usize,
    ) -> Result<()> {
        let opts = crate::plot::DiscreteNyquistOptions {
            n_points: n_points.max(2),
            legend: false,
            ..Default::default()
        };
        save_nyquist_svg_discrete_multi(&[(self, "H(z)")], path, width, height, &opts)
    }

    /// Nyquist プロット（詳細オプション版）
    pub fn plot_nyquist_svg(
        &self,
        path: &str,
        width: u32,
        height: u32,
        opts: &crate::plot::DiscreteNyquistOptions,
    ) -> Result<()> {
        save_nyquist_svg_discrete_multi(&[(self, "H(z)")], path, width, height, opts)
    }

    /// Nyquist プロット（複数系列）
    pub fn plot_nyquist_svg_multi(
        series: &[(&Self, &str)],
        path: &str,
        width: u32,
        height: u32,
        opts: &crate::plot::DiscreteNyquistOptions,
    ) -> Result<()> {
        save_nyquist_svg_discrete_multi(series, path, width, height, opts)
    }

    /// 単一ループブロック図（負帰還/正帰還）を SVG へ保存（離散）
    pub fn plot_block_feedback_svg(
        &self,
        path: &str,
        width: u32,
        height: u32,
        negative_feedback: bool,
        feedback_label: Option<&str>,
    ) -> Result<()> {
        let g_label = format!("{}", self.display());
        save_block_feedback_svg(
            &g_label,
            path,
            width,
            height,
            negative_feedback,
            feedback_label,
        )
    }
}

impl ContinuousTransferFunction {
    /// Bode プロット（簡易版）: f_min..f_max を対数で n_points サンプル
    pub fn plot_bode_svg_simple(
        &self,
        path: &str,
        width: u32,
        height: u32,
        f_min_hz: f64,
        f_max_hz: f64,
        n_points: usize,
    ) -> Result<()> {
        crate::plot::save_bode_svg_continuous(
            self, path, width, height, f_min_hz, f_max_hz, n_points,
        )
    }

    /// Bode プロット（詳細オプション版）
    pub fn plot_bode_svg(
        &self,
        path: &str,
        width: u32,
        height: u32,
        opts: &crate::plot::ContinuousBodeOptions,
    ) -> Result<()> {
        crate::plot::save_bode_svg_continuous_multi(&[(self, "G(s)")], path, width, height, opts)
    }

    /// Bode プロット（複数系列）
    pub fn plot_bode_svg_multi(
        series: &[(&Self, &str)],
        path: &str,
        width: u32,
        height: u32,
        opts: &crate::plot::ContinuousBodeOptions,
    ) -> Result<()> {
        crate::plot::save_bode_svg_continuous_multi(series, path, width, height, opts)
    }

    /// Nyquist プロット（簡易版）: f_min..f_max を対数で n_points サンプル
    pub fn plot_nyquist_svg_simple(
        &self,
        path: &str,
        width: u32,
        height: u32,
        f_min_hz: f64,
        f_max_hz: f64,
        n_points: usize,
    ) -> Result<()> {
        let opts = crate::plot::ContinuousNyquistOptions {
            n_points: n_points.max(2),
            f_min_hz,
            f_max_hz,
            legend: false,
            log_freq: true,
            ..Default::default()
        };
        crate::plot::save_nyquist_svg_continuous_multi(
            &[(self, "G(s)")],
            path,
            width,
            height,
            &opts,
        )
    }

    /// Nyquist プロット（詳細オプション版）
    pub fn plot_nyquist_svg(
        &self,
        path: &str,
        width: u32,
        height: u32,
        opts: &crate::plot::ContinuousNyquistOptions,
    ) -> Result<()> {
        crate::plot::save_nyquist_svg_continuous_multi(&[(self, "G(s)")], path, width, height, opts)
    }

    /// Nyquist プロット（複数系列）
    pub fn plot_nyquist_svg_multi(
        series: &[(&Self, &str)],
        path: &str,
        width: u32,
        height: u32,
        opts: &crate::plot::ContinuousNyquistOptions,
    ) -> Result<()> {
        crate::plot::save_nyquist_svg_continuous_multi(series, path, width, height, opts)
    }

    /// 単一ループブロック図（負帰還/正帰還）を SVG へ保存（連続）
    pub fn plot_block_feedback_svg(
        &self,
        path: &str,
        width: u32,
        height: u32,
        negative_feedback: bool,
        feedback_label: Option<&str>,
    ) -> Result<()> {
        let g_label = format!("{}", self.display());
        save_block_feedback_svg(
            &g_label,
            path,
            width,
            height,
            negative_feedback,
            feedback_label,
        )
    }
}
