use super::*;

// Inhomogeneous with constant forcing: a_n + c1 a_{n-1} (+ c2 a_{n-2}) = b
pub fn solve_inhomogeneous_constant(coeffs: Vec<R>, initials: Vec<E>, b: E) -> E {
    match coeffs.len() {
        0 => b, // a_n = b
        1 => {
            let c1e = r_to_e(&coeffs[0]);
            // particular p = b / (1 + c1) when 1+c1 != 0
            let denom = (E::int(1) + c1e.clone()).simplify();
            let p = (b.clone() / denom).simplify();
            let a0 = initials.get(0).cloned().unwrap_or(E::int(0));
            // homogeneous solution with shifted initial: a_n^h = (-c1)^n * (a0 - p)
            let hom = solve_order1(&coeffs[0], (a0 - p.clone()).simplify());
            (hom + p).simplify()
        }
        2 => {
            let c1e = r_to_e(&coeffs[0]);
            let c2e = r_to_e(&coeffs[1]);
            let denom = (E::int(1) + c1e.clone() + c2e.clone()).simplify();
            let p = (b.clone() / denom).simplify();
            let a0 = initials.get(0).cloned().unwrap_or(E::int(0));
            let a1 = initials.get(1).cloned().unwrap_or(E::int(0));
            // reduce to homogeneous by shifting: define b_n = a_n - p, then b_n + c1 b_{n-1} + c2 b_{n-2} = 0
            let hom = solve_order2(
                &coeffs[0],
                &coeffs[1],
                &vec![(a0 - p.clone()).simplify(), (a1 - p.clone()).simplify()],
            );
            (hom + p).simplify()
        }
        _ => {
            // 一般次数 k>=3: p = b / (1 + c1 + ... + ck)
            let mut denom = E::int(1);
            for c in &coeffs {
                denom = (denom + r_to_e(c)).simplify();
            }
            let p = (b.clone() / denom).simplify();
            // b_n = a_n - p で同次へ還元
            let k = coeffs.len();
            let mut shifted: Vec<E> = Vec::with_capacity(k);
            for i in 0..k {
                let ai = initials.get(i).cloned().unwrap_or(E::int(0));
                shifted.push((ai - p.clone()).simplify());
            }
            let hom = solve_homogeneous(coeffs, shifted);
            (hom + p).simplify()
        }
    }
}

// Inhomogeneous with exponential forcing: a_n + c1 a_{n-1} + ... + ck a_{n-k} = b * q^n
// coeffs: [c1, c2, ..., ck], initials: [a0, a1, ..., a_{k-1}], b: amplitude (SymbolicExpr), q: Rational base
pub fn solve_inhomogeneous_exponential(coeffs: Vec<R>, initials: Vec<E>, b: E, q: R) -> E {
    let k = coeffs.len();
    if k == 0 {
        return (b * E::pow(r_to_e(&q), E::Symbol("n".into()))).simplify();
    }
    // multiplicity s of q as a root of characteristic polynomial
    let p = characteristic_polynomial(&coeffs);
    let roots = p.find_roots_symbolic();
    let qe = r_to_e(&q);
    let mut s_mult = 0usize;
    for z in roots {
        if z.im.to_string() == "0" && z.re == qe {
            s_mult += 1;
        }
    }
    // Build particular ansatz basis: b_j(n) = n^j q^n for j=0..s_mult (non-resonant -> s_mult=0)
    let n_sym = E::Symbol("n".into());
    let qn = E::pow(qe.clone(), n_sym.clone());
    let mut pbasis: Vec<E> = Vec::with_capacity(s_mult + 1);
    for j in 0..=s_mult {
        let poly = if j == 0 {
            E::int(1)
        } else {
            E::pow(n_sym.clone(), E::int(j as i64))
        };
        pbasis.push((poly * qn.clone()).simplify());
    }
    // Linear system A * C = y, where A_{i,j} = L[b_j](i), y_i = b * q^i, for i=0..s_mult
    let mut a_mtx: Vec<Vec<E>> = vec![vec![E::int(0); s_mult + 1]; s_mult + 1];
    for i in 0..=s_mult {
        for j in 0..=s_mult {
            // L[T](i) = T(i) + c1 T(i-1) + ... + ck T(i-k)
            let mut acc = subst_n(&pbasis[j], i as i64);
            for (t, c) in coeffs.iter().enumerate() {
                // t=0..k-1 maps to c_{t+1}
                let val = subst_n(&pbasis[j], i as i64 - (t as i64 + 1));
                acc = (acc + (r_to_e(c) * val).simplify()).simplify();
            }
            a_mtx[i][j] = acc;
        }
    }
    let y_vec: Vec<E> = (0..=s_mult)
        .map(|i| (b.clone() * subst_n(&qn, i as i64)).simplify())
        .collect();
    let c_vec = gauss_solve(a_mtx, y_vec).unwrap_or_else(|| vec![E::int(0); s_mult + 1]);
    let p_of_n = E::add(
        pbasis
            .into_iter()
            .enumerate()
            .map(|(j, term)| (c_vec[j].clone() * term).simplify())
            .collect(),
    )
    .simplify();
    // Shift initials by subtracting particular, solve homogeneous, then add back particular
    let mut shifted: Vec<E> = Vec::with_capacity(k);
    for i in 0..k {
        let ai = initials.get(i).cloned().unwrap_or(E::int(0));
        shifted.push((ai - subst_n(&p_of_n, i as i64)).simplify());
    }
    let hom = solve_homogeneous(coeffs, shifted);
    (hom + p_of_n).simplify()
}
