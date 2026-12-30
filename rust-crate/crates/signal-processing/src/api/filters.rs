use super::*;

impl SignalProcessingApi {
    // --- FIR design helpers (window method, normalized frequency) ---
    pub fn design_fir_lowpass_taps(
        num_taps: usize,
        normalized_cutoff: f64,
        window_type: &str,
        kaiser_beta: f64,
    ) -> Result<Vec<f64>> {
        validate_fir_inputs(num_taps, normalized_cutoff, None)?;
        let wt = parse_window_type(window_type, kaiser_beta)?;
        Ok(crate::fir::design_fir_lowpass(
            num_taps,
            normalized_cutoff,
            wt,
        ))
    }

    pub fn design_fir_highpass_taps(
        num_taps: usize,
        normalized_cutoff: f64,
        window_type: &str,
        kaiser_beta: f64,
    ) -> Result<Vec<f64>> {
        validate_fir_inputs(num_taps, normalized_cutoff, None)?;
        let wt = parse_window_type(window_type, kaiser_beta)?;
        Ok(crate::fir::design_fir_highpass(
            num_taps,
            normalized_cutoff,
            wt,
        ))
    }

    pub fn design_fir_bandpass_taps(
        num_taps: usize,
        normalized_f1: f64,
        normalized_f2: f64,
        window_type: &str,
        kaiser_beta: f64,
    ) -> Result<Vec<f64>> {
        validate_fir_inputs(num_taps, normalized_f1, Some(normalized_f2))?;
        let wt = parse_window_type(window_type, kaiser_beta)?;
        Ok(crate::fir::design_fir_bandpass(
            num_taps,
            normalized_f1,
            normalized_f2,
            wt,
        ))
    }

    pub fn design_fir_bandstop_taps(
        num_taps: usize,
        normalized_f1: f64,
        normalized_f2: f64,
        window_type: &str,
        kaiser_beta: f64,
    ) -> Result<Vec<f64>> {
        validate_fir_inputs(num_taps, normalized_f1, Some(normalized_f2))?;
        let wt = parse_window_type(window_type, kaiser_beta)?;
        Ok(crate::fir::design_fir_bandstop(
            num_taps,
            normalized_f1,
            normalized_f2,
            wt,
        ))
    }

    // --- IIR design+apply helpers (digital, Hz spec) ---
    pub fn iir_butterworth_apply_f64(
        x: Vec<f64>,
        fs: f64,
        order: usize,
        spec: &str,
        f1_hz: f64,
        f2_hz: f64,
    ) -> Result<Vec<f64>> {
        let spec = parse_digital_filter_spec(spec, f1_hz, f2_hz)?;
        validate_iir_inputs(fs, order, &spec)?;
        let filt = crate::iir::IIRFilter::design_digital_butterworth(order, fs, spec);
        let sig = crate::signal::Signal::new(x, fs);
        Ok(filt.apply(&sig).data().to_vec())
    }

    pub fn iir_chebyshev1_apply_f64(
        x: Vec<f64>,
        fs: f64,
        order: usize,
        ripple_db: f64,
        spec: &str,
        f1_hz: f64,
        f2_hz: f64,
    ) -> Result<Vec<f64>> {
        if !ripple_db.is_finite() || ripple_db < 0.0 {
            return Err(invalid_arg("ripple_db must be a finite number >= 0"));
        }
        let spec = parse_digital_filter_spec(spec, f1_hz, f2_hz)?;
        validate_iir_inputs(fs, order, &spec)?;
        let filt = crate::iir::IIRFilter::design_digital_chebyshev1(order, ripple_db, fs, spec);
        let sig = crate::signal::Signal::new(x, fs);
        Ok(filt.apply(&sig).data().to_vec())
    }

    pub fn iir_chebyshev2_apply_f64(
        x: Vec<f64>,
        fs: f64,
        order: usize,
        stopband_atten_db: f64,
        spec: &str,
        f1_hz: f64,
        f2_hz: f64,
    ) -> Result<Vec<f64>> {
        if !stopband_atten_db.is_finite() || stopband_atten_db <= 0.0 {
            return Err(invalid_arg("stopband_atten_db must be a finite number > 0"));
        }
        let spec = parse_digital_filter_spec(spec, f1_hz, f2_hz)?;
        validate_iir_inputs(fs, order, &spec)?;
        let filt =
            crate::iir::IIRFilter::design_digital_chebyshev2(order, stopband_atten_db, fs, spec);
        let sig = crate::signal::Signal::new(x, fs);
        Ok(filt.apply(&sig).data().to_vec())
    }
}
