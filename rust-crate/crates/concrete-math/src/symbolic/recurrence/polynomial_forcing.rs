use super::*;

// Inhomogeneous with polynomial forcing: a_n + c1 a_{n-1} + ... + ck a_{n-k} = f(n),
// where f(n) = \sum_{j=0}^d p_j n^j
// coeffs: [c1, ..., ck], initials: [a0, ..., a_{k-1}], p: polynomial coefficients lowest degree first
pub fn solve_inhomogeneous_polynomial(coeffs: Vec<R>, initials: Vec<E>, p: Vec<E>) -> E {
    let k = coeffs.len();
    // f(n) expression builder
    let n_sym = E::Symbol("n".into());
    let build_poly = |p: &Vec<E>| -> E {
        let mut terms: Vec<E> = Vec::new();
        for (j, cj) in p.iter().enumerate() {
            let term = if j == 0 {
                cj.clone()
            } else {
                (cj.clone() * E::pow(n_sym.clone(), E::int(j as i64))).simplify()
            };
            terms.push(term);
        }
        E::add(terms).simplify()
    };
    let f_expr = build_poly(&p);
    if k == 0 {
        return f_expr;
    }
    // multiplicity of root 1
    let pchar = characteristic_polynomial(&coeffs);
    let roots = pchar.find_roots_symbolic();
    let one = E::int(1);
    let mut s_mult = 0usize;
    for z in roots {
        if z.im.to_string() == "0" && z.re == one {
            s_mult += 1;
        }
    }
    // degree of forcing
    let deg = if p.is_empty() { 0 } else { p.len() - 1 };
    let ans_deg = deg + s_mult; // raise degree by multiplicity when resonant at r=1
                                // particular ansatz: P(n) = \sum_{j=0}^{ans_deg} A_j n^j
    let mut pbasis: Vec<E> = Vec::with_capacity(ans_deg + 1);
    for j in 0..=ans_deg {
        pbasis.push(if j == 0 {
            E::int(1)
        } else {
            E::pow(n_sym.clone(), E::int(j as i64))
        });
    }
    // Build system A*C = y, where A_{i,j} = L[n^j](i), y_i = f(i), i=0..ans_deg
    let mut a_mtx: Vec<Vec<E>> = vec![vec![E::int(0); ans_deg + 1]; ans_deg + 1];
    for i in 0..=ans_deg {
        for j in 0..=ans_deg {
            let mut acc = subst_n(&pbasis[j], i as i64);
            for (t, c) in coeffs.iter().enumerate() {
                let val = subst_n(&pbasis[j], i as i64 - (t as i64 + 1));
                acc = (acc + (r_to_e(c) * val).simplify()).simplify();
            }
            a_mtx[i][j] = acc;
        }
    }
    let y_vec: Vec<E> = (0..=ans_deg).map(|i| subst_n(&f_expr, i as i64)).collect();
    let c_vec = gauss_solve(a_mtx, y_vec).unwrap_or_else(|| vec![E::int(0); ans_deg + 1]);
    let p_of_n = E::add(
        (0..=ans_deg)
            .map(|j| (c_vec[j].clone() * pbasis[j].clone()).simplify())
            .collect(),
    )
    .simplify();
    // shift initials and combine with homogeneous
    let mut shifted: Vec<E> = Vec::with_capacity(k);
    for i in 0..k {
        let ai = initials.get(i).cloned().unwrap_or(E::int(0));
        shifted.push((ai - subst_n(&p_of_n, i as i64)).simplify());
    }
    let hom = solve_homogeneous(coeffs, shifted);
    (hom + p_of_n).simplify()
}

// Inhomogeneous with arith-geom forcing: a_n + c1 a_{n-1} + ... + ck a_{n-k} = (\sum p_j n^j) q^n
// coeffs: [c1, ..., ck], initials: [a0..a_{k-1}], p: poly coeffs lowest degree first (E), q: Rational
pub fn solve_inhomogeneous_arith_geom(coeffs: Vec<R>, initials: Vec<E>, p: Vec<E>, q: R) -> E {
    solve_inhomogeneous_arith_geom_multiple(coeffs, initials, vec![(p, q)])
}

pub fn solve_inhomogeneous_arith_geom_multiple(
    coeffs: Vec<R>,
    initials: Vec<E>,
    terms: Vec<(Vec<E>, R)>,
) -> E {
    let k = coeffs.len();
    if k == 0 {
        let mut total_forcing = E::int(0);
        let n_sym = E::Symbol("n".into());
        for (p, q) in terms {
            let mut poly_terms = Vec::new();
            for (j, cj) in p.iter().enumerate() {
                let term = if j == 0 {
                    cj.clone()
                } else {
                    (cj.clone() * E::pow(n_sym.clone(), E::int(j as i64))).simplify()
                };
                poly_terms.push(term);
            }
            let p_expr = E::add(poly_terms).simplify();
            total_forcing =
                (total_forcing + p_expr * E::pow(E::Rational(q), n_sym.clone())).simplify();
        }
        return total_forcing;
    }

    // Solve for total particular solution using superposition
    let mut total_particular = E::int(0);
    let n_sym = E::Symbol("n".into());

    for (p, q) in terms {
        // multiplicity s when q is a root of characteristic polynomial
        let pchar = characteristic_polynomial(&coeffs);
        let roots = pchar.find_roots_symbolic();
        let qe = E::Rational(q.clone());
        let mut s_mult = 0usize;
        for z in roots {
            if z.im.to_string() == "0" && z.re == qe {
                s_mult += 1;
            }
        }

        let deg = if p.is_empty() { 0 } else { p.len() - 1 };
        let ans_deg = deg + s_mult;
        let qn = E::pow(qe.clone(), n_sym.clone());
        let mut pbasis: Vec<E> = Vec::with_capacity(ans_deg + 1);
        for j in 0..=ans_deg {
            let poly = if j == 0 {
                E::int(1)
            } else {
                E::pow(n_sym.clone(), E::int(j as i64))
            };
            pbasis.push((poly * qn.clone()).simplify());
        }

        let mut a_mtx: Vec<Vec<E>> = vec![vec![E::int(0); ans_deg + 1]; ans_deg + 1];
        for i in 0..=ans_deg {
            for j in 0..=ans_deg {
                let mut acc = subst_n(&pbasis[j], i as i64);
                for (t, c) in coeffs.iter().enumerate() {
                    let val = subst_n(&pbasis[j], i as i64 - (t as i64 + 1));
                    acc = (acc + (r_to_e(c) * val).simplify()).simplify();
                }
                a_mtx[i][j] = acc;
            }
        }

        let mut poly_terms = Vec::new();
        for (j, cj) in p.iter().enumerate() {
            let term = if j == 0 {
                cj.clone()
            } else {
                (cj.clone() * E::pow(n_sym.clone(), E::int(j as i64))).simplify()
            };
            poly_terms.push(term);
        }
        let p_expr = E::add(poly_terms).simplify();
        let f_i = |i: i64| -> E { (subst_n(&p_expr, i) * subst_n(&qn, i)).simplify() };
        let y_vec: Vec<E> = (0..=ans_deg).map(|i| f_i(i as i64)).collect();
        let c_vec = gauss_solve(a_mtx, y_vec).unwrap_or_else(|| vec![E::int(0); ans_deg + 1]);
        let particular = E::add(
            (0..=ans_deg)
                .map(|j| (c_vec[j].clone() * pbasis[j].clone()).simplify())
                .collect(),
        )
        .simplify();
        total_particular = (total_particular + particular).simplify();
    }

    // shift initials: b_i = a_i - total_particular(i)
    let mut shifted: Vec<E> = Vec::with_capacity(k);
    for i in 0..k {
        let ai = initials.get(i).cloned().unwrap_or(E::int(0));
        shifted.push((ai - subst_n(&total_particular, i as i64)).simplify());
    }
    let hom = solve_homogeneous(coeffs, shifted);
    (hom + total_particular).simplify()
}
