use super::*;

#[inline]
fn pad_image_top_left(src: &Image<f32>, pw: usize, ph: usize) -> Image<f32> {
    let mut out = Image::<f32>::new(pw, ph);
    let w = src.width().min(pw);
    let h = src.height().min(ph);
    for y in 0..h {
        let dst_row = &mut out.as_mut_slice()[y * pw..y * pw + w];
        let src_row = &src.as_slice()[y * src.width()..y * src.width() + w];
        dst_row.copy_from_slice(src_row);
    }
    out
}

#[inline]
fn pad_kernel_shift_center(kernel: &Kernel<f32>, pw: usize, ph: usize) -> Image<f32> {
    // Correlation準拠（カーネルを反転しない）で、中心(kcx,kcy)が原点(0,0)に来るよう循環シフト
    let kcx = (kernel.width as isize) / 2;
    let kcy = (kernel.height as isize) / 2;
    let mut out = Image::<f32>::new(pw, ph);
    let pw_i = pw as isize;
    let ph_i = ph as isize;
    for j in 0..kernel.height as isize {
        for i in 0..kernel.width as isize {
            let v = kernel.data[(j as usize) * kernel.width + (i as usize)];
            let xx = (i - kcx).rem_euclid(pw_i) as usize;
            let yy = (j - kcy).rem_euclid(ph_i) as usize;
            out.as_mut_slice()[yy * pw + xx] = v;
        }
    }
    out
}

#[inline]
fn complex_mul_pointwise(
    xr: &Image<f32>,
    xi: &Image<f32>,
    hr: &Image<f32>,
    hi: &Image<f32>,
) -> (Image<f32>, Image<f32>) {
    let w = xr.width();
    let h = xr.height();
    debug_assert_eq!(xi.width(), w);
    debug_assert_eq!(hr.width(), w);
    debug_assert_eq!(hi.width(), w);
    debug_assert_eq!(xi.height(), h);
    debug_assert_eq!(hr.height(), h);
    debug_assert_eq!(hi.height(), h);
    let mut yr = Image::<f32>::new(w, h);
    let mut yi = Image::<f32>::new(w, h);
    let a = xr.as_slice();
    let b = xi.as_slice();
    let c = hr.as_slice();
    let d = hi.as_slice();
    for idx in 0..(w * h) {
        // (a+jb)*(c+jd) = (ac-bd) + j(ad+bc)
        let re = a[idx] * c[idx] - b[idx] * d[idx];
        let im = a[idx] * d[idx] + b[idx] * c[idx];
        yr.as_mut_slice()[idx] = re;
        yi.as_mut_slice()[idx] = im;
    }
    (yr, yi)
}

#[inline]
fn crop_same(src: &Image<f32>, w: usize, h: usize, kcx: usize, kcy: usize) -> Image<f32> {
    // "same" 取り出し: (kcx,kcy) から w×h を切り出す
    let mut out = Image::<f32>::new(w, h);
    let pw = src.width();
    let _ph = src.height();
    for y in 0..h {
        let sy = y + kcy;
        let dst_row = &mut out.as_mut_slice()[y * w..y * w + w];
        let src_row = &src.as_slice()[sy * pw + kcx..sy * pw + kcx + w];
        dst_row.copy_from_slice(src_row);
    }
    out
}

/// 2D FFT 畳み込み（f32）。ゼロパディング → 周波数領域乗算 → 逆変換 → "same" サイズ切り出し。
/// 境界はゼロ拡張相当（Borderは扱いません）。
pub fn convolve2d_fft_f32(src: &Image<f32>, kernel: &Kernel<f32>) -> Image<f32> {
    let w = src.width();
    let h = src.height();
    let kw = kernel.width;
    let kh = kernel.height;
    let out_w = w + kw - 1;
    let out_h = h + kh - 1;

    // pad
    let xpad = pad_image_top_left(src, out_w, out_h);
    let hpad = pad_kernel_shift_center(kernel, out_w, out_h);

    // DFTs
    let (xr, xi) = dft::dft2d(&xpad);
    let (hr, hi) = dft::dft2d(&hpad);

    // Multiply in frequency domain
    let (yr, yi) = complex_mul_pointwise(&xr, &xi, &hr, &hi);

    // Inverse DFT
    let y = dft::idft2d(&yr, &yi);

    // Crop to same size (align kernel center)
    let kcx = kw / 2;
    let kcy = kh / 2;
    crop_same(&y, w, h, kcx, kcy)
}

/// 2D FFT 畳み込み（u8 入出力）。内部計算は f32。
pub fn convolve2d_fft_u8(src: &Image<u8>, kernel: &Kernel<f32>) -> Image<u8> {
    let src32 = src.map(|v| v as f32);
    let y32 = convolve2d_fft_f32(&src32, kernel);
    y32.map(|v| v.round().clamp(0.0, 255.0) as u8)
}
