use super::*;

impl DiscreteTransferFunction {
    /// Bode（離散）SVG を文字列で返す（単系列）
    pub fn bode_svg_string(
        &self,
        width: u32,
        height: u32,
        opts: &crate::plot::DiscreteBodeOptions,
    ) -> String {
        let mut buf: Vec<u8> = Vec::with_capacity(32 * 1024);
        let _ = write_bode_svg_discrete_multi(&[(self, "H(z)")], &mut buf, width, height, opts);
        String::from_utf8(buf).unwrap_or_default()
    }

    /// Bode（離散）簡易設定 SVG を文字列で返す
    pub fn bode_svg_simple_string(&self, width: u32, height: u32, n_points: usize) -> String {
        let opts = crate::plot::DiscreteBodeOptions {
            n_points: n_points.max(2),
            legend: false,
            x_axis: crate::plot::DiscreteXAxis::Hz,
            ..Default::default()
        };
        self.bode_svg_string(width, height, &opts)
    }

    /// Nyquist（離散）SVG を文字列で返す（単系列）
    pub fn nyquist_svg_string(
        &self,
        width: u32,
        height: u32,
        opts: &crate::plot::DiscreteNyquistOptions,
    ) -> String {
        let mut buf: Vec<u8> = Vec::with_capacity(32 * 1024);
        let _ = write_nyquist_svg_discrete_multi(&[(self, "H(z)")], &mut buf, width, height, opts);
        String::from_utf8(buf).unwrap_or_default()
    }

    /// Nyquist（離散）簡易設定 SVG を文字列で返す
    pub fn nyquist_svg_simple_string(&self, width: u32, height: u32, n_points: usize) -> String {
        let opts = crate::plot::DiscreteNyquistOptions {
            n_points: n_points.max(2),
            legend: false,
            ..Default::default()
        };
        self.nyquist_svg_string(width, height, &opts)
    }

    /// ブロック図（離散）SVG を文字列で返す
    pub fn block_feedback_svg_string(
        &self,
        width: u32,
        height: u32,
        negative_feedback: bool,
        feedback_label: Option<&str>,
    ) -> String {
        let mut buf: Vec<u8> = Vec::with_capacity(8 * 1024);
        let g_label = format!("{}", self.display());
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
}

impl ContinuousTransferFunction {
    /// Bode（連続）SVG を文字列で返す（単系列）
    pub fn bode_svg_string(
        &self,
        width: u32,
        height: u32,
        opts: &crate::plot::ContinuousBodeOptions,
    ) -> String {
        let mut buf: Vec<u8> = Vec::with_capacity(32 * 1024);
        let _ = write_bode_svg_continuous_multi(&[(self, "G(s)")], &mut buf, width, height, opts);
        String::from_utf8(buf).unwrap_or_default()
    }

    /// Bode（連続）簡易設定 SVG を文字列で返す
    pub fn bode_svg_simple_string(
        &self,
        width: u32,
        height: u32,
        f_min_hz: f64,
        f_max_hz: f64,
        n_points: usize,
    ) -> String {
        let opts = crate::plot::ContinuousBodeOptions {
            n_points: n_points.max(2),
            f_min_hz,
            f_max_hz,
            legend: false,
            ..Default::default()
        };
        self.bode_svg_string(width, height, &opts)
    }

    /// Nyquist（連続）SVG を文字列で返す（単系列）
    pub fn nyquist_svg_string(
        &self,
        width: u32,
        height: u32,
        opts: &crate::plot::ContinuousNyquistOptions,
    ) -> String {
        let mut buf: Vec<u8> = Vec::with_capacity(32 * 1024);
        let _ =
            write_nyquist_svg_continuous_multi(&[(self, "G(s)")], &mut buf, width, height, opts);
        String::from_utf8(buf).unwrap_or_default()
    }

    /// Nyquist（連続）簡易設定 SVG を文字列で返す
    pub fn nyquist_svg_simple_string(
        &self,
        width: u32,
        height: u32,
        f_min_hz: f64,
        f_max_hz: f64,
        n_points: usize,
    ) -> String {
        let opts = crate::plot::ContinuousNyquistOptions {
            n_points: n_points.max(2),
            f_min_hz,
            f_max_hz,
            legend: false,
            log_freq: true,
            ..Default::default()
        };
        self.nyquist_svg_string(width, height, &opts)
    }

    /// ブロック図（連続）SVG を文字列で返す
    pub fn block_feedback_svg_string(
        &self,
        width: u32,
        height: u32,
        negative_feedback: bool,
        feedback_label: Option<&str>,
    ) -> String {
        let mut buf: Vec<u8> = Vec::with_capacity(8 * 1024);
        let g_label = format!("{}", self.display());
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
}
