use super::*;

impl Polynomial<f64> {
    pub(super) fn find_roots_deg_1(p: Vec<Complex<f64>>) -> Vec<Complex<f64>> {
        let mut roots = Vec::new();
        if p.len() < 2 || p[1].is_zero() {
            return roots;
        }
        roots.push(-p[0] / p[1]);
        roots
    }

    pub(super) fn find_roots_deg_2(p: Vec<Complex<f64>>) -> Vec<Complex<f64>> {
        let mut roots = Vec::new();
        if p.len() < 3 {
            return roots;
        }
        let c2 = p[2];
        let c1 = p[1];
        let c0 = p[0];
        let delta = (c1 * c1 - 4.0 * c2 * c0).sqrt();
        roots.push((-c1 + delta) / (2.0 * c2));
        roots.push((-c1 - delta) / (2.0 * c2));
        roots
    }

    pub(super) fn find_roots_deg_3(p: Vec<Complex<f64>>) -> Vec<Complex<f64>> {
        if p.len() < 4 {
            return Vec::new();
        }
        let a3 = p[3];
        if a3 == Complex::new(0.0, 0.0) {
            return Vec::new();
        }
        let a2 = p[2];
        let a1 = p[1];
        let a0 = p[0];
        let inv = Complex::new(1.0, 0.0) / a3;
        let p2 = a2 * inv;
        let q2 = a1 * inv;
        let r2 = a0 * inv;
        let third = Complex::new(1.0 / 3.0, 0.0);
        let shift = p2 * third;
        let a_d = q2 - (p2 * p2) * third;
        let b_d = r2 - p2 * q2 * third
            + (Complex::new(2.0, 0.0) / Complex::new(27.0, 0.0)) * p2 * p2 * p2;
        let half = Complex::new(0.5, 0.0);
        let a3d = a_d / Complex::new(3.0, 0.0);
        let b2d = b_d * half;
        let discriminant = b2d * b2d + a3d * a3d * a3d;
        let mut roots = Vec::with_capacity(3);
        if discriminant == Complex::new(0.0, 0.0) {
            let c = cubic_root(-b2d);
            roots.push((Complex::new(2.0, 0.0) * c) - shift);
            roots.push((-c) - shift);
            roots.push((-c) - shift);
        } else {
            let sqrt_d = discriminant.sqrt();
            let u = cubic_root(-b2d + sqrt_d);
            let v = cubic_root(-b2d - sqrt_d);
            let omega = Complex::new(-0.5, (3.0f64).sqrt() / 2.0);
            let omega2 = Complex::new(-0.5, -(3.0f64).sqrt() / 2.0);
            let y1 = u + v;
            let y2 = omega * u + omega2 * v;
            let y3 = omega2 * u + omega * v;
            roots.push(y1 - shift);
            roots.push(y2 - shift);
            roots.push(y3 - shift);
        }
        roots
    }

    pub(super) fn find_roots_deg_4(p: Vec<Complex<f64>>) -> Vec<Complex<f64>> {
        if p.len() < 5 {
            return Vec::new();
        }
        let a4 = p[4];
        if a4 == Complex::new(0.0, 0.0) {
            return Vec::new();
        }
        let a3 = p[3];
        let a2 = p[2];
        let a1 = p[1];
        let a0 = p[0];
        let inv = Complex::new(1.0, 0.0) / a4;
        let b = a3 * inv;
        let c = a2 * inv;
        let d = a1 * inv;
        let e = a0 * inv;
        let half = Complex::new(0.5, 0.0);
        let b2 = b * b;
        let b3 = b2 * b;
        let b4 = b2 * b2;
        let p_ = c - (Complex::new(3.0, 0.0) / Complex::new(8.0, 0.0)) * b2;
        let q_ = d - (Complex::new(1.0, 0.0) / Complex::new(2.0, 0.0)) * b * c
            + (Complex::new(1.0, 0.0) / Complex::new(8.0, 0.0)) * b3;
        let r_ = e - (Complex::new(1.0, 0.0) / Complex::new(4.0, 0.0)) * b * d
            + (Complex::new(1.0, 0.0) / Complex::new(16.0, 0.0)) * b2 * c
            - (Complex::new(3.0, 0.0) / Complex::new(256.0, 0.0)) * b4;

        if q_.norm() < 1e-14 {
            let quad = vec![r_, p_, Complex::new(1.0, 0.0)];
            let z_roots = Self::find_roots_deg_2(quad);
            let mut roots = Vec::new();
            for z in z_roots {
                let s = z.sqrt();
                roots.push(s - b / Complex::new(4.0f64, 0.0f64));
                roots.push(-s - b / Complex::new(4.0f64, 0.0f64));
            }
            return roots;
        }
        let p_half = p_ / Complex::new(2.0, 0.0);
        let term = (Complex::new(4.0, 0.0) * r_ * p_ - q_ * q_) / Complex::new(8.0, 0.0);
        let z_roots = Self::find_roots_deg_3(vec![term, -r_, -p_half, Complex::new(1.0, 0.0)]);
        let z0 = z_roots[0];
        let big_r = (z0 * z0 - r_ + p_ * z0).sqrt();
        let big_s = if big_r == Complex::new(0.0, 0.0) {
            Complex::new(0.0, 0.0)
        } else {
            (Complex::new(2.0, 0.0) * z0 - p_ - q_ / big_r).sqrt() / Complex::new(2.0, 0.0)
        };
        let big_t = if big_r == Complex::new(0.0, 0.0) {
            Complex::new(0.0, 0.0)
        } else {
            (Complex::new(2.0, 0.0) * z0 - p_ + q_ / big_r).sqrt() / Complex::new(2.0, 0.0)
        };
        let shift = b / Complex::new(4.0, 0.0);
        let roots = vec![
            -shift + half * (big_r + (big_s + big_t)),
            -shift + half * (big_r - (big_s + big_t)),
            -shift + half * (-big_r + (big_s - big_t)),
            -shift + half * (-big_r - (big_s - big_t)),
        ];
        roots
    }
}
