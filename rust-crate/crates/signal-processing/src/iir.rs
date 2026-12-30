use crate::signal::Signal;
use lti_systems::continuous::TransferFunction as ContinuousTransferFunction;
use lti_systems::discrete::TransferFunction as DiscreteTransferFunction;
use lti_systems::zpk;
use num_complex::Complex;
use polynomial::core::Polynomial;
use std::f64::consts::PI;

/// IIR フィルタ型（分子 b と分母 a の多項式）。係数は低次→高次。
#[derive(Clone, Debug, PartialEq)]
pub struct IIRFilter {
    tf: DiscreteTransferFunction,
}

impl IIRFilter {
    /// a[0] を 1 に正規化して保持（a[0] == 0 はパニック）。
    pub fn new(mut b: Polynomial<f64>, mut a: Polynomial<f64>) -> Self {
        let a0 = a.coeffs.first().copied().unwrap_or(1.0);
        assert!(a0 != 0.0, "a[0] must not be zero");
        if (a0 - 1.0).abs() > 0.0 {
            for c in b.coeffs.iter_mut() {
                *c /= a0;
            }
            for c in a.coeffs.iter_mut() {
                *c /= a0;
            }
        }
        Self {
            tf: DiscreteTransferFunction::new(b, a),
        }
    }

    /// サンプリング周波数を指定して生成
    pub fn new_with_fs(mut b: Polynomial<f64>, mut a: Polynomial<f64>, fs: f64) -> Self {
        let a0 = a.coeffs.first().copied().unwrap_or(1.0);
        assert!(a0 != 0.0, "a[0] must not be zero");
        if (a0 - 1.0).abs() > 0.0 {
            for c in b.coeffs.iter_mut() {
                *c /= a0;
            }
            for c in a.coeffs.iter_mut() {
                *c /= a0;
            }
        }
        Self {
            tf: DiscreteTransferFunction::new_with_fs(b, a, fs),
        }
    }

    /// 伝達関数から IIRFilter を生成
    pub fn from_transfer(tf: &DiscreteTransferFunction) -> Self {
        Self { tf: tf.clone() }
    }

    /// 自身を伝達関数として取得
    pub fn as_transfer(&self) -> DiscreteTransferFunction {
        self.tf.clone()
    }

    /// 直接型Iで適用した結果を返す（内部は既存差分方程式）。
    pub fn apply(&self, x: &Signal) -> Signal {
        let y_vec = self.tf.apply(x.data());
        Signal::new(y_vec, x.sample_rate())
    }

    /// デジタル Butterworth IIR を設計（プリワープ双一次）。
    /// - fs: サンプリング周波数 [Hz]
    /// - spec: 目標特性（Hz 指定）
    pub fn design_digital_butterworth(order: usize, fs: f64, spec: DigitalFilterSpec) -> Self {
        assert!(order >= 1);
        assert!(fs > 0.0);
        use DigitalFilterSpec as D;
        // 1) アナログ正規化LPをZPKで作成（wc=1）
        let zpk_lp = design_analog_butterworth_lp(order, 1.0);
        // 2) 仕様に応じてアナログZPKへ変換（必要な場合は周波数プリワープ）
        let ctf = match spec {
            D::Lowpass { fc_hz } => {
                let wc = 2.0 * std::f64::consts::PI * fc_hz;
                let zpk = lp_zpk_to(&zpk_lp, AnalogFilterSpec::Lowpass { wc });
                ContinuousTransferFunction::from_zpk(&zpk).to_discrete_bilinear_prewarp(fs, fc_hz)
            }
            D::Highpass { fc_hz } => {
                let wc = 2.0 * std::f64::consts::PI * fc_hz;
                let zpk = lp_zpk_to(&zpk_lp, AnalogFilterSpec::Highpass { wc });
                ContinuousTransferFunction::from_zpk(&zpk).to_discrete_bilinear_prewarp(fs, fc_hz)
            }
            D::Bandpass { f1_hz, f2_hz } => {
                assert!(f2_hz > f1_hz && f1_hz > 0.0);
                // エッジ周波数をプリワープしてアナログBPに変換 → 通常双一次
                let w1 = prewarp_rad_per_s(fs, f1_hz);
                let w2 = prewarp_rad_per_s(fs, f2_hz);
                let zpk = lp_zpk_to(&zpk_lp, AnalogFilterSpec::Bandpass { w1, w2 });
                ContinuousTransferFunction::from_zpk(&zpk).to_discrete_bilinear(fs)
            }
            D::Bandstop { f1_hz, f2_hz } => {
                assert!(f2_hz > f1_hz && f1_hz > 0.0);
                let w1 = prewarp_rad_per_s(fs, f1_hz);
                let w2 = prewarp_rad_per_s(fs, f2_hz);
                let zpk = lp_zpk_to(&zpk_lp, AnalogFilterSpec::Bandstop { w1, w2 });
                ContinuousTransferFunction::from_zpk(&zpk).to_discrete_bilinear(fs)
            }
        };
        IIRFilter::from_transfer(&ctf)
    }

    /// デジタル Chebyshev I IIR を設計（プリワープ双一次）。
    pub fn design_digital_chebyshev1(
        order: usize,
        ripple_db: f64,
        fs: f64,
        spec: DigitalFilterSpec,
    ) -> Self {
        assert!(order >= 1);
        assert!(ripple_db >= 0.0);
        assert!(fs > 0.0);
        use DigitalFilterSpec as D;
        let zpk_lp = design_analog_chebyshev1_lp(order, ripple_db, 1.0);
        let dtf = match spec {
            D::Lowpass { fc_hz } => {
                let wc = 2.0 * std::f64::consts::PI * fc_hz;
                let zpk = lp_zpk_to(&zpk_lp, AnalogFilterSpec::Lowpass { wc });
                ContinuousTransferFunction::from_zpk(&zpk).to_discrete_bilinear_prewarp(fs, fc_hz)
            }
            D::Highpass { fc_hz } => {
                let wc = 2.0 * std::f64::consts::PI * fc_hz;
                let zpk = lp_zpk_to(&zpk_lp, AnalogFilterSpec::Highpass { wc });
                ContinuousTransferFunction::from_zpk(&zpk).to_discrete_bilinear_prewarp(fs, fc_hz)
            }
            D::Bandpass { f1_hz, f2_hz } => {
                assert!(f2_hz > f1_hz && f1_hz > 0.0);
                let w1 = prewarp_rad_per_s(fs, f1_hz);
                let w2 = prewarp_rad_per_s(fs, f2_hz);
                let zpk = lp_zpk_to(&zpk_lp, AnalogFilterSpec::Bandpass { w1, w2 });
                ContinuousTransferFunction::from_zpk(&zpk).to_discrete_bilinear(fs)
            }
            D::Bandstop { f1_hz, f2_hz } => {
                assert!(f2_hz > f1_hz && f1_hz > 0.0);
                let w1 = prewarp_rad_per_s(fs, f1_hz);
                let w2 = prewarp_rad_per_s(fs, f2_hz);
                let zpk = lp_zpk_to(&zpk_lp, AnalogFilterSpec::Bandstop { w1, w2 });
                ContinuousTransferFunction::from_zpk(&zpk).to_discrete_bilinear(fs)
            }
        };
        IIRFilter::from_transfer(&dtf)
    }

    /// デジタル Chebyshev II IIR を設計（プリワープ双一次）。
    pub fn design_digital_chebyshev2(
        order: usize,
        stopband_atten_db: f64,
        fs: f64,
        spec: DigitalFilterSpec,
    ) -> Self {
        assert!(order >= 1);
        assert!(stopband_atten_db > 0.0);
        assert!(fs > 0.0);
        use DigitalFilterSpec as D;
        let zpk_lp = design_analog_chebyshev2_lp(order, stopband_atten_db, 1.0);
        let dtf = match spec {
            D::Lowpass { fc_hz } => {
                let wc = 2.0 * std::f64::consts::PI * fc_hz;
                let zpk = lp_zpk_to(&zpk_lp, AnalogFilterSpec::Lowpass { wc });
                ContinuousTransferFunction::from_zpk(&zpk).to_discrete_bilinear_prewarp(fs, fc_hz)
            }
            D::Highpass { fc_hz } => {
                let wc = 2.0 * std::f64::consts::PI * fc_hz;
                let zpk = lp_zpk_to(&zpk_lp, AnalogFilterSpec::Highpass { wc });
                ContinuousTransferFunction::from_zpk(&zpk).to_discrete_bilinear_prewarp(fs, fc_hz)
            }
            D::Bandpass { f1_hz, f2_hz } => {
                assert!(f2_hz > f1_hz && f1_hz > 0.0);
                let w1 = prewarp_rad_per_s(fs, f1_hz);
                let w2 = prewarp_rad_per_s(fs, f2_hz);
                let zpk = lp_zpk_to(&zpk_lp, AnalogFilterSpec::Bandpass { w1, w2 });
                ContinuousTransferFunction::from_zpk(&zpk).to_discrete_bilinear(fs)
            }
            D::Bandstop { f1_hz, f2_hz } => {
                assert!(f2_hz > f1_hz && f1_hz > 0.0);
                let w1 = prewarp_rad_per_s(fs, f1_hz);
                let w2 = prewarp_rad_per_s(fs, f2_hz);
                let zpk = lp_zpk_to(&zpk_lp, AnalogFilterSpec::Bandstop { w1, w2 });
                ContinuousTransferFunction::from_zpk(&zpk).to_discrete_bilinear(fs)
            }
        };
        IIRFilter::from_transfer(&dtf)
    }
}

impl Signal {
    /// IIR フィルタを適用。
    pub fn apply_iir(&self, filt: &IIRFilter) -> Signal {
        filt.apply(self)
    }
}

// ===== ローパス → 他特性 変換 (連続系, ZPKベース) =====

/// ターゲット特性の指定
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AnalogFilterSpec {
    Lowpass { wc: f64 },
    Highpass { wc: f64 },
    Bandpass { w1: f64, w2: f64 },
    Bandstop { w1: f64, w2: f64 },
}

/// デジタルIIR設計用の仕様（Hz 単位）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DigitalFilterSpec {
    Lowpass { fc_hz: f64 },
    Highpass { fc_hz: f64 },
    Bandpass { f1_hz: f64, f2_hz: f64 },
    Bandstop { f1_hz: f64, f2_hz: f64 },
}

mod transform;
pub use transform::*;
mod analog;
pub use analog::*;
