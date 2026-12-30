use super::*;

/// 周波数領域の複素スペクトル。DFT/FFTの出力と同形。
#[derive(Clone, Debug, PartialEq)]
pub struct Spectrum {
    data: Vec<Complex<f64>>, // 長さN（DFTサイズ）
    sample_rate: f64,        // 入力信号と同じサンプルレート
}

impl Spectrum {
    pub fn new(data: Vec<Complex<f64>>, sample_rate: f64) -> Self {
        Self { data, sample_rate }
    }
    pub fn len(&self) -> usize {
        self.data.len()
    }
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
    pub fn sample_rate(&self) -> f64 {
        self.sample_rate
    }
    pub fn data(&self) -> &[Complex<f64>] {
        &self.data
    }
    pub fn into_inner(self) -> (Vec<Complex<f64>>, f64) {
        (self.data, self.sample_rate)
    }
    /// k番目のビンの周波数(Hz)
    pub fn bin_hz(&self, k: usize) -> f64 {
        if self.is_empty() {
            return 0.0;
        }
        (k as f64) * self.sample_rate / (self.len() as f64)
    }
    pub fn magnitude(&self, k: usize) -> f64 {
        self.data.get(k).map(|c| c.norm()).unwrap_or(0.0)
    }
    pub fn magnitudes(&self) -> Vec<f64> {
        self.data.iter().map(|c| c.norm()).collect()
    }

    /// 対数振幅(dB)の簡易SVGプロット。
    pub fn save_svg_magnitude_db(
        &self,
        path: &str,
        width: u32,
        height: u32,
    ) -> std::io::Result<()> {
        use std::fs::File;
        use std::io::Write;
        let mut f = File::create(path)?;
        let w = width as f64;
        let h = height as f64;
        let n = self.len();
        writeln!(f, "<svg xmlns='http://www.w3.org/2000/svg' width='{width}' height='{height}' viewBox='0 0 {width} {height}'>")?;
        writeln!(f, "<rect width='100%' height='100%' fill='white' />")?;
        if n > 1 {
            let max_k = (n - 1) as f64;
            write!(
                f,
                "<polyline fill='none' stroke='black' stroke-width='1' points='"
            )?;
            for (k, c) in self.data.iter().enumerate() {
                let x = (k as f64 / max_k) * w;
                let mag = c.norm();
                let db = if mag > 0.0 {
                    20.0 * mag.log10()
                } else {
                    -120.0
                };
                // dB を [0, -120] → [0,h] にマップ（0dBが上）
                let y = h * (1.0 - ((db + 120.0) / 120.0));
                write!(f, "{x:.3},{y:.3} ")?;
            }
            writeln!(f, "' />")?;
        }
        writeln!(f, "</svg>")?;
        Ok(())
    }

    /// 軸・凡例・複数系列対応の SVG（スペクトル用）。self の振幅(dB)を 1 系列として描画。
    pub fn save_svg_magnitude_db_with_axes(
        &self,
        path: &str,
        width: u32,
        height: u32,
        label: &str,
    ) -> std::io::Result<()> {
        let mags: Vec<f64> = self
            .data
            .iter()
            .map(|c| {
                let m = c.norm();
                if m > 0.0 {
                    20.0 * m.log10()
                } else {
                    -120.0
                }
            })
            .collect();
        let s = Series { y: &mags, label };
        plot::save_svg_time_series(path, width, height, &[s], Some(self.sample_rate))
    }

    /// 複数スペクトルの dB 振幅を重ね描き。全系列のサンプルレートが同一前提。
    pub fn save_svg_magnitude_db_multi(
        path: &str,
        width: u32,
        height: u32,
        labeled_specs: &[(&Spectrum, &str)],
    ) -> std::io::Result<()> {
        if labeled_specs.is_empty() {
            return Ok(());
        }
        let sr = labeled_specs[0].0.sample_rate;
        let mag_vecs: Vec<Vec<f64>> = labeled_specs
            .iter()
            .map(|(sp, _)| {
                sp.data
                    .iter()
                    .map(|c| {
                        let m = c.norm();
                        if m > 0.0 {
                            20.0 * m.log10()
                        } else {
                            -120.0
                        }
                    })
                    .collect()
            })
            .collect();
        let series: Vec<Series> = mag_vecs
            .iter()
            .zip(labeled_specs.iter())
            .map(|(v, (_, label))| Series {
                y: v.as_slice(),
                label,
            })
            .collect();
        plot::save_svg_time_series(path, width, height, &series, Some(sr))
    }
}

impl AsRef<[Complex<f64>]> for Spectrum {
    fn as_ref(&self) -> &[Complex<f64>] {
        &self.data
    }
}

impl From<(Vec<Complex<f64>>, f64)> for Spectrum {
    fn from(value: (Vec<Complex<f64>>, f64)) -> Self {
        Spectrum::new(value.0, value.1)
    }
}

impl From<Spectrum> for Vec<Complex<f64>> {
    fn from(value: Spectrum) -> Self {
        value.data
    }
}
impl fmt::Display for Spectrum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let n = self.len();
        let fs = self.sample_rate;
        let preview_n = n.min(6);
        let mut parts: Vec<String> = Vec::with_capacity(preview_n);
        for i in 0..preview_n {
            let c = self.data[i];
            parts.push(format!("{:.4}+{:.4}j", c.re, c.im));
        }
        let ell = if n > preview_n { ", …" } else { "" };
        write!(
            f,
            "Spectrum(N={}, fs={:.3}Hz): [{}{}]",
            n,
            fs,
            parts.join(", "),
            ell
        )
    }
}
