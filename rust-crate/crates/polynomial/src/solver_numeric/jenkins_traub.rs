use super::*;

impl Polynomial<f64> {
    fn to_monic_complex(p: &Self) -> Polynomial<Complex<f64>> {
        let mut pc = p.to_complex();
        let lc = pc.coeffs.last().cloned().unwrap_or_else(Complex::zero);
        if lc != Complex::new(0.0, 0.0) && lc != Complex::new(1.0, 0.0) {
            pc = &pc / &Polynomial::new(vec![lc]);
        }
        pc
    }

    fn newton_polish(
        p: &Polynomial<Complex<f64>>,
        mut z: Complex<f64>,
        max_iter: usize,
        tol: f64,
    ) -> Complex<f64> {
        let d = p.differentiate();
        for _ in 0..max_iter {
            let f = p.eval(z);
            if f.norm() < tol {
                break;
            }
            let fp = d.eval(z);
            if fp == Complex::new(0.0, 0.0) {
                break;
            }
            z -= f / fp;
        }
        z
    }

    fn deflate_with_estimate(
        mut p: Polynomial<Complex<f64>>,
        s: Complex<f64>,
        real_thr: f64,
        roots: &mut Vec<Complex<f64>>,
    ) -> Polynomial<Complex<f64>> {
        if s.im.abs() < real_thr {
            let s_real = Complex::new(s.re, 0.0f64);
            roots.push(s_real);
            let s_real_poly: Polynomial<Complex<f64>> =
                Polynomial::new(vec![-s_real, Complex::new(1.0f64, 0.0f64)]);
            let (np, _r) = p.div_rem(&s_real_poly);
            p = np.monic();
        } else {
            let sc = s.conj();
            roots.push(s);
            roots.push(sc);
            let s_complex_poly: Polynomial<Complex<f64>> =
                Polynomial::new(vec![s * sc, -(s + sc), Complex::new(1.0f64, 0.0f64)]);
            let (np, _r) = p.div_rem(&s_complex_poly);
            p = np.monic();
        }
        p
    }

    fn finish_low_degree(p: Polynomial<Complex<f64>>, roots: &mut Vec<Complex<f64>>) {
        if p.deg() == 2 {
            roots.extend(Self::find_roots_deg_2(p.coeffs));
        } else if p.deg() == 1 {
            roots.extend(Self::find_roots_deg_1(p.coeffs));
        }
    }

    pub(super) fn find_roots_jenkins_traub_hybrid(p: &Self) -> Vec<Complex<f64>> {
        let deg = p.deg();
        if deg <= 0 {
            return Vec::new();
        }
        let mut roots = Vec::with_capacity(deg as usize);
        let mut pc = Self::to_monic_complex(p);

        let real_poly = Polynomial::new(pc.coeffs.iter().map(|c| c.re).collect::<Vec<f64>>());
        let mut seeds = Self::find_roots_durand_kerner(&real_poly);
        if seeds.is_empty() {
            return Self::find_roots_jenkins_traub_pure(p);
        }

        let tol = 1e-12;
        let real_thr = 1e-10;
        while pc.deg() > 2 {
            seeds.sort_by(|a, b| {
                pc.eval(*a)
                    .norm()
                    .partial_cmp(&pc.eval(*b).norm())
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            let mut s = seeds.remove(0);
            s = Self::newton_polish(&pc, s, 50, tol);
            pc = Self::deflate_with_estimate(pc, s, real_thr, &mut roots);
            seeds.retain(|z| (*z - s).norm() > 1e-6 && (*z - s.conj()).norm() > 1e-6);
        }
        Self::finish_low_degree(pc, &mut roots);
        roots
    }

    pub(super) fn find_roots_jenkins_traub_pure(p: &Self) -> Vec<Complex<f64>> {
        let deg = p.deg();
        if deg <= 0 {
            return Vec::new();
        }
        let mut roots = Vec::with_capacity(deg as usize);

        let mut p = Self::to_monic_complex(p);

        let max_ratio = p
            .coeffs
            .iter()
            .take(p.coeffs.len().saturating_sub(1))
            .map(|c| c.norm())
            .fold(0.0f64, f64::max);
        let root_bound = 1.0 + max_ratio;

        const NO_SHIFT_ITER: usize = 5;
        const REAL_THRESHOLD: f64 = 1e-10;

        let mut guard = 0usize;
        let mut stagnation = 0usize;
        while p.deg() > 2 {
            let deg_before = p.deg();
            let mut h: Polynomial<Complex<f64>> = p.differentiate();
            for _ in 0..NO_SHIFT_ITER {
                h = Self::calc_h_lambda(&p, &h, &Complex::zero());
            }

            const MAX_TRIES: usize = 5;
            const EPS_ACCEPT: f64 = 1e-8;
            let mut best_s = Complex::new(0.0, 0.0);
            let mut best_res = f64::INFINITY;

            for tri in 0..MAX_TRIES {
                let candidates = 12usize;
                let radius = root_bound.clamp(0.5, 10.0) * (1.0 + 0.05 * (tri as f64));
                let mut s = Complex::new(1.0, 0.0);
                let mut best_metric = f64::INFINITY;
                for k in 0..candidates {
                    let theta = 2.0 * std::f64::consts::PI * (k as f64) / (candidates as f64);
                    let s0 = Complex::new(radius * theta.cos(), radius * theta.sin());
                    let pe = p.eval(s0);
                    let he = h.eval(s0);
                    let metric = if he == Complex::new(0.0, 0.0) {
                        f64::INFINITY
                    } else {
                        (pe / he).norm()
                    };
                    if metric < best_metric && metric.is_finite() {
                        best_metric = metric;
                        s = s0;
                    }
                }

                for _ in 0..20 {
                    h = Self::calc_h_lambda(&p, &h, &s);
                    let he = h.eval(s);
                    if he == Complex::new(0.0, 0.0) {
                        break;
                    }
                    let t = s - p.eval(s) / he;
                    if (t - s).norm() < 1e-8 {
                        s = t;
                        break;
                    }
                    s = t;
                }

                for _ in 0..10 {
                    let p_s = p.eval(s);
                    if p_s.norm() < EPS_ACCEPT {
                        break;
                    }
                    h = Self::calc_h_lambda(&p, &h, &s);
                    let he = h.eval(s);
                    if he == Complex::new(0.0, 0.0) {
                        break;
                    }
                    s -= p_s / he;
                }

                for _ in 0..3 {
                    let p_s = p.eval(s);
                    if p_s.norm() < EPS_ACCEPT {
                        break;
                    }
                    let he = h.eval(s);
                    if he == Complex::new(0.0, 0.0) {
                        break;
                    }
                    s -= p_s / he;
                }

                let res = p.eval(s).norm();
                if res < best_res {
                    best_res = res;
                    best_s = s;
                }
                if res < EPS_ACCEPT {
                    break;
                }

                let jitter = Complex::new(1e-3 * (tri as f64 + 1.0), -1e-3 * (tri as f64 + 1.0));
                s += jitter;
            }

            p = Self::deflate_with_estimate(p, best_s, REAL_THRESHOLD, &mut roots);

            guard += 1;
            if guard > 50 {
                break;
            }
            if p.deg() >= deg_before {
                stagnation += 1;
            } else {
                stagnation = 0;
            }
            if stagnation >= 3 {
                break;
            }
        }

        Self::finish_low_degree(p, &mut roots);
        roots
    }

    fn calc_h_lambda(
        p_complex: &Polynomial<Complex<f64>>,
        h_before: &Polynomial<Complex<f64>>,
        shift: &Complex<f64>,
    ) -> Polynomial<Complex<f64>> {
        let mut denom = p_complex.eval(*shift);
        if denom == Complex::new(0.0, 0.0) {
            let eps = Complex::new(1e-12, 1e-12);
            denom = p_complex.eval(*shift + eps);
        }
        let ratio = h_before.eval(*shift) / denom;
        let ratio_poly = Polynomial::new(vec![ratio]);
        let poly_dividend = h_before - &(p_complex * &ratio_poly);
        let poly_divisor = Polynomial::new(vec![-*shift, Complex::new(1.0, 0.0)]);
        &poly_dividend / &poly_divisor
    }
}
