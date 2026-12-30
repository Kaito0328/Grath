use super::*;

/// 2D データを PNG グレースケールで保存（data は row-major、長さ = width*height）。
/// vmin..vmax に正規化（クランプあり）。invert_y=true で Y 軸を画像上で上向きに。
pub fn save_png_grayscale(
    path: &str,
    width: u32,
    height: u32,
    data: &[f64],
    vmin: f64,
    vmax: f64,
    invert_y: bool,
) -> ImageResult<()> {
    assert_eq!(data.len(), (width as usize) * (height as usize));
    let mut img = image::GrayImage::new(width, height);
    let denom = if vmax > vmin { vmax - vmin } else { 1.0 };
    for y in 0..height {
        let src_y = if invert_y { height - 1 - y } else { y } as usize;
        let row_off = src_y * (width as usize);
        for x in 0..width {
            let v = data[row_off + x as usize];
            let t = ((v - vmin) / denom).clamp(0.0, 1.0);
            let g = (t * 255.0).round() as u8;
            img.put_pixel(x, y, Luma([g]));
        }
    }
    img.save(path)
}

/// 2D データを PNG ヒートマップで保存（簡易 viridis 風の補間）。
pub fn save_png_heatmap(
    path: &str,
    width: u32,
    height: u32,
    data: &[f64],
    vmin: f64,
    vmax: f64,
    invert_y: bool,
) -> ImageResult<()> {
    assert_eq!(data.len(), (width as usize) * (height as usize));
    let mut img: RgbImage = RgbImage::new(width, height);
    let denom = if vmax > vmin { vmax - vmin } else { 1.0 };
    for y in 0..height {
        let src_y = if invert_y { height - 1 - y } else { y } as usize;
        let row_off = src_y * (width as usize);
        for x in 0..width {
            let v = data[row_off + x as usize];
            let t = ((v - vmin) / denom).clamp(0.0, 1.0) as f32;
            let (r, g, b) = viridis_approx(t);
            img.put_pixel(x, y, Rgb([r, g, b]));
        }
    }
    img.save(path)
}

// ごく簡易な viridis 近似（5点の線形補間）。
fn viridis_approx(t: f32) -> (u8, u8, u8) {
    // anchor colors from viridis at t ~ [0, 0.25, 0.5, 0.75, 1]
    const C: [(u8, u8, u8); 5] = [
        (68, 1, 84),    // purple
        (59, 82, 139),  // blue
        (33, 145, 140), // teal
        (94, 201, 98),  // green
        (253, 231, 37), // yellow
    ];
    let t = t.clamp(0.0, 1.0);
    let seg = (t * 4.0).floor() as usize;
    if seg >= 4 {
        return C[4];
    }
    let local = t * 4.0 - seg as f32; // in [0,1)
    let (r0, g0, b0) = C[seg];
    let (r1, g1, b1) = C[seg + 1];
    let lerp = |a: u8, b: u8| -> u8 { (a as f32 + local * (b as f32 - a as f32)).round() as u8 };
    (lerp(r0, r1), lerp(g0, g1), lerp(b0, b1))
}
