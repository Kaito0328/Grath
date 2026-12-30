use super::*;

// ---- Root-based PFE for a single repeated irreducible quadratic factor Q^m (stub; falls back) ----
pub(super) fn pfe_via_repeated_quadratic_root_based(
    num: &Polynomial<R>,
    den: &Polynomial<R>,
    poly_part: &Polynomial<R>,
    linear_factors: &Vec<(R, usize)>,
    quad: &(Polynomial<R>, usize),
) -> Option<E> {
    // Preconditions
    let (q, m) = quad;
    if q.deg() != 2 {
        return None;
    }
    // roots of q (complex conjugate)
    let mut roots = q.find_roots_symbolic();
    if roots.len() != 2 {
        return None;
    }
    let z = roots.remove(0);
    let zc = roots.remove(0);
    // ensure conjugate pairing
    let conj_z = conj(&z);
    if !(zc.re == conj_z.re && zc.im == conj_z.im) {
        // try swap
        let z2 = zc.clone();
        let zc2 = z.clone();
        let conj_z2 = conj(&z2);
        if !(zc2.re == conj_z2.re && zc2.im == conj_z2.im) {
            return None;
        }
    }

    // Helper: factorial as E rational scalar complex
    fn inv_fact_c(n: usize) -> C {
        let f = factorial(n as u32);
        let r = R::from_int(1) / R::from_int(f as i64);
        C::from_real(E::Rational(r.simplified()))
    }
    // series coeffs at complex point: p^{(k)}(z)/k!
    fn series_at(p: &Polynomial<R>, z: &C, kmax: usize) -> Vec<C> {
        let mut cur = p.clone();
        let mut out: Vec<C> = Vec::with_capacity(kmax + 1);
        for k in 0..=kmax {
            let v = eval_poly_at_complex(&cur, z);
            let scaled = v.mul(&inv_fact_c(k));
            out.push(scaled);
            cur = differentiate_poly(&cur);
        }
        out
    }
    // compute A_j via series division of N/G where G = D/(x-z)^m
    let m_us = *m as usize;
    let n_series = series_at(num, &z, m_us - 1);
    // D series up to 2m-1
    let d_series = series_at(den, &z, 2 * m_us - 1);
    // build G_series: shift by m
    let mut g_series: Vec<C> = Vec::with_capacity(m_us);
    for t in 0..m_us {
        g_series.push(d_series.get(t + m_us)?.clone());
    }
    // if G_series[0] == 0 -> not a root of exact multiplicity m
    if g_series[0].re.clone().simplify().is_zero() && g_series[0].im.clone().simplify().is_zero() {
        return None;
    }
    // H = N/G series via division
    let mut h_series: Vec<C> = vec![C::zero(); m_us];
    // H0
    h_series[0] = n_series[0].clone() / g_series[0].clone();
    for n in 1..m_us {
        let mut acc = C::zero();
        for i in 1..=n {
            let gi = g_series.get(i).cloned().unwrap_or_else(C::zero);
            if !(gi.re.clone().simplify().is_zero() && gi.im.clone().simplify().is_zero()) {
                acc = acc.add(&gi.mul(&h_series[n - i]));
            }
        }
        let nume = n_series[n].clone() - acc;
        h_series[n] = nume / g_series[0].clone();
    }
    // A_j = H[m - j]
    let mut a_coeffs: Vec<C> = vec![C::zero(); m_us + 1]; // 1..=m
    for j in 1..=m_us {
        a_coeffs[j] = h_series[m_us - j].clone();
    }

    // Build numerator polynomials for each power p=j as coefficients in y = x - a
    let x = E::Symbol("x".into());
    let a = z.re.clone().simplify();
    let b = z.im.clone().simplify();
    let y = (x.clone() + E::mul(vec![E::int(-1), a.clone()]).simplify()).simplify();

    // binomial helper
    fn comb(n: usize, k: usize) -> R {
        if k > n {
            return R::from_int(0);
        }
        let mut num: u128 = 1;
        let mut den: u128 = 1;
        let kk = k.min(n - k);
        for i in 1..=kk {
            num *= (n - (kk - i)) as u128;
            den *= i as u128;
        }
        // reduce to Rational
        let mut nn = num as i128;
        let mut dd = den as i128;
        // gcd
        let mut a = nn.abs() as i64;
        let mut b_g = dd.abs() as i64;
        while b_g != 0 {
            let t = a % b_g;
            a = b_g;
            b_g = t;
        }
        let g = a as i128;
        nn /= g;
        dd /= g;
        R::new(nn as i64, dd as i64).simplified()
    }
    fn pow_e(mut base: E, exp: usize) -> E {
        if exp == 0 {
            return E::int(1);
        }
        let mut acc = base.clone();
        for _ in 1..exp {
            acc = (acc * base.clone()).simplify();
        }
        acc
    }
    fn add_coeff(vec: &mut Vec<E>, deg: usize, val: E) {
        while vec.len() <= deg {
            vec.push(E::int(0));
        }
        vec[deg] = (vec[deg].clone() + val).simplify();
    }
    fn re_i_pow_times_a(a: &C, t: usize) -> E {
        // Re( a * i^t )
        match t % 4 {
            0 => a.re.clone().simplify(),
            1 => (-a.im.clone()).simplify(),
            2 => (-a.re.clone()).simplify(),
            _ => a.im.clone().simplify(),
        }
    }

    // poly_numer[p]: coefficients for y^k
    let mut poly_numer: Vec<Vec<E>> = vec![vec![]; m_us + 1];
    for j in 1..=m_us {
        let aj = a_coeffs[j].clone();
        for k in 0..=j {
            let cbin = E::Rational(comb(j, k));
            let t = j - k; // power of i*b
            let re_part = re_i_pow_times_a(&aj, t);
            let b_pow = if t == 0 {
                E::int(1)
            } else {
                pow_e(b.clone(), t)
            };
            let coeff = (E::int(2) * cbin * re_part * b_pow).simplify();
            add_coeff(&mut poly_numer[j], k, coeff);
        }
    }

    // reduction using y^2 = Q - b^2; accumulate polynomial overflow when p goes to 0
    let b2 = (b.clone() * b.clone()).simplify();
    let mut poly_overflow: Vec<E> = vec![]; // coefficients for y^k (polynomial part)
    for p in (1..=m_us).rev() {
        loop {
            let deg = if poly_numer[p].is_empty() {
                0
            } else {
                poly_numer[p].len() - 1
            };
            if deg <= 1 {
                break;
            }
            let c = poly_numer[p][deg].clone();
            // remove highest term
            poly_numer[p].pop();
            let new_deg = deg - 2;
            // distribute: c*y^{deg}/Q^p = c*y^{new_deg}/Q^{p-1} - c*b^2*y^{new_deg}/Q^p
            if p > 1 {
                add_coeff(&mut poly_numer[p - 1], new_deg, c.clone());
            } else {
                // goes to polynomial part
                add_coeff(&mut poly_overflow, new_deg, c.clone());
            }
            let minus = (-(c.clone() * b2.clone())).simplify();
            add_coeff(&mut poly_numer[p], new_deg, minus);
        }
    }

    // Build final expression terms
    let mut terms: Vec<E> = Vec::new();
    // polynomial base
    let poly_expr = poly_part.eval_expr(x.clone());
    let mut poly_total = poly_expr;
    // add polynomial overflow (in y powers)
    for (k, coeff) in poly_overflow.into_iter().enumerate() {
        if k == 0 {
            poly_total = (poly_total + coeff).simplify();
        } else if k == 1 {
            poly_total = (poly_total + coeff * y.clone()).simplify();
        } else {
            poly_total = (poly_total + coeff * pow_e(y.clone(), k)).simplify();
        }
    }
    terms.push(poly_total);
    // Linear (rational) repeated roots terms
    if !linear_factors.is_empty() {
        let xsym = E::Symbol("x".into());
        for (r, mlin) in linear_factors.iter() {
            let lin = Polynomial::new(vec![(-r.clone()).simplified(), R::from_int(1)]);
            let linp = pow_poly(&lin, *mlin);
            let g = poly_div_exact(den, &linp)?;
            let h_num = num.clone();
            let h_den = g.clone();
            for j in 1..=*mlin {
                let korder = (*mlin - j) as usize;
                let mut cur_num = h_num.clone();
                let mut cur_den = h_den.clone();
                for _ in 0..korder {
                    let n_prime = differentiate_poly(&cur_num);
                    let d_prime = differentiate_poly(&cur_den);
                    let top = &(&n_prime * &cur_den) - &(&cur_num * &d_prime);
                    let bot = &cur_den * &cur_den;
                    cur_num = top;
                    cur_den = bot;
                }
                let nr = cur_num.eval(r.clone());
                let dr = cur_den.eval(r.clone());
                if dr.is_zero() {
                    return None;
                }
                let mut a_j = nr / dr;
                let fact = factorial((mlin - j) as u32);
                a_j = a_j / R::from_int(fact as i64);
                if !a_j.is_zero() {
                    let base = (xsym.clone() + E::Rational((-r.clone()).simplified())).simplify();
                    let term = (E::Rational(a_j.simplified()) * E::pow(base, E::int(-(j as i64))))
                        .simplify();
                    terms.push(term);
                }
            }
        }
    }
    // Quadratic chain terms (now degree <=1 per power)
    let q_expr = {
        let base = y.clone();
        (E::pow(base, E::int(2)) + b2).simplify()
    };
    for p in 1..=m_us {
        if poly_numer[p].is_empty() {
            continue;
        }
        let c0 = poly_numer[p].get(0).cloned().unwrap_or(E::int(0));
        let c1 = poly_numer[p].get(1).cloned().unwrap_or(E::int(0));
        // β y + γ → β x + (γ - β a)
        let beta = c1;
        let gamma = c0;
        let gamma_x =
            (gamma.clone() + (beta.clone() * (E::int(-1) * a.clone()).simplify())).simplify();
        let numer = (beta * x.clone() + gamma_x).simplify();
        let term = (numer * E::pow(q_expr.clone(), E::int(-(p as i64)))).simplify();
        terms.push(term);
    }
    Some(E::add(terms).simplify())
}
