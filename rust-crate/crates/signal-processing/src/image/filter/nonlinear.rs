use super::*;

/// メディアンフィルタ（正方ウィンドウ）
pub fn median_filter_f32(src: &Image<f32>, radius: usize, border: Border) -> Image<f32> {
    let w = src.width();
    let h = src.height();
    let mut out = Image::<f32>::new(w, h);
    let r = radius as isize;
    let size = (2 * radius + 1) as isize;
    let n = (size * size) as usize;
    let mid = n / 2;
    let mut window = Vec::<f32>::with_capacity(n);
    for y in 0..h {
        for x in 0..w {
            window.clear();
            for j in -r..=r {
                for i in -r..=r {
                    window.push(sample_with_border_f32(
                        src,
                        x as isize + i,
                        y as isize + j,
                        border,
                    ));
                }
            }
            let (_, m, _) = window.select_nth_unstable_by(mid, |a, b| {
                a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal)
            });
            out.as_mut_slice()[y * w + x] = *m;
        }
    }
    out
}

pub fn median_filter_u8(src: &Image<u8>, radius: usize, border: Border) -> Image<u8> {
    let w = src.width();
    let h = src.height();
    let mut out = Image::<u8>::new(w, h);
    let r = radius as isize;
    let size = (2 * radius + 1) as isize;
    let n = (size * size) as usize;
    let mid = n / 2;
    let mut window = Vec::<u8>::with_capacity(n);
    for y in 0..h {
        for x in 0..w {
            window.clear();
            for j in -r..=r {
                for i in -r..=r {
                    window.push(sample_with_border_u8(
                        src,
                        x as isize + i,
                        y as isize + j,
                        border,
                    ));
                }
            }
            let (_, m, _) = window.select_nth_unstable(mid);
            out.as_mut_slice()[y * w + x] = *m;
        }
    }
    out
}

/// バイラテラルフィルタ（f32 グレースケール）
/// radius: 近傍半径、sigma_s: 空間、sigma_r: 輝度
pub fn bilateral_filter_f32(
    src: &Image<f32>,
    radius: usize,
    sigma_s: f32,
    sigma_r: f32,
    border: Border,
) -> Image<f32> {
    let w = src.width();
    let h = src.height();
    let mut out = Image::<f32>::new(w, h);
    let rs2 = 2.0 * sigma_s * sigma_s;
    let rr2 = 2.0 * sigma_r * sigma_r;
    // 事前に空間カーネルを用意
    let r = radius as isize;
    let size = 2 * radius + 1;
    let mut spatial = vec![0.0f32; size * size];
    for j in -r..=r {
        for i in -r..=r {
            let idx = (j + radius as isize) as usize * size + (i + radius as isize) as usize;
            let d2 = (i * i + j * j) as f32;
            spatial[idx] = (-(d2) / rs2).exp();
        }
    }
    for y in 0..h {
        for x in 0..w {
            let center = sample_with_border_f32(src, x as isize, y as isize, border);
            let mut num = 0.0f32;
            let mut den = 0.0f32;
            for j in -r..=r {
                for i in -r..=r {
                    let s = sample_with_border_f32(src, x as isize + i, y as isize + j, border);
                    let diff = s - center;
                    let wr = (-(diff * diff) / rr2).exp();
                    let ws = spatial
                        [(j + radius as isize) as usize * size + (i + radius as isize) as usize];
                    let wgt = ws * wr;
                    num += wgt * s;
                    den += wgt;
                }
            }
            out.as_mut_slice()[y * w + x] = if den > 0.0 { num / den } else { center };
        }
    }
    out
}

pub fn bilateral_filter_u8(
    src: &Image<u8>,
    radius: usize,
    sigma_s: f32,
    sigma_r: f32,
    border: Border,
) -> Image<u8> {
    let src32 = src.map(|v| v as f32);
    let y32 = bilateral_filter_f32(&src32, radius, sigma_s, sigma_r, border);
    y32.map(|v| v.round().clamp(0.0, 255.0) as u8)
}
