use super::*;

pub(super) fn characteristic_polynomial(coeffs: &[R]) -> Polynomial<R> {
    // P(x) = x^k + c1 x^{k-1} + ... + ck
    let k = coeffs.len();
    let mut v: Vec<R> = Vec::with_capacity(k + 1);
    // low→high: degree 0..k
    for j in 0..k {
        v.push(coeffs[k - 1 - j].clone());
    }
    v.push(R::from_int(1));
    Polynomial::new(v)
}

pub(super) fn solve_order_k_distinct_real(coeffs: &[R], initials: &Vec<E>) -> E {
    let k = coeffs.len();
    if k == 0 {
        return E::int(0);
    }
    let p = characteristic_polynomial(coeffs);
    let roots = p.find_roots_symbolic();
    if roots.len() != k {
        return E::Symbol("/* TODO: root count mismatch */".into());
    }
    // group real roots by value to multiplicities
    let mut groups: Vec<(E, usize)> = Vec::new();
    'outer: for z in roots {
        if z.im.to_string() != "0" {
            return E::Symbol("/* TODO: complex roots */".into());
        }
        let re = z.re;
        for (rr, m) in groups.iter_mut() {
            if *rr == re {
                *m += 1;
                continue 'outer;
            }
        }
        groups.push((re, 1));
    }
    // build basis functions b_t(n): for each group (r, mult), terms n^m r^n (m=0..mult-1)
    let mut basis: Vec<E> = Vec::with_capacity(k);
    for (r, mult) in &groups {
        for m in 0..*mult {
            let n_sym = E::Symbol("n".into());
            let poly_n = if m == 0 {
                E::int(1)
            } else {
                E::pow(n_sym.clone(), E::int(m as i64))
            };
            basis.push((poly_n * E::pow(r.clone(), n_sym.clone())).simplify());
        }
    }
    // Build linear system M * A = y from first k initial values: y_i = a_i
    let mut mtx: Vec<Vec<E>> = vec![vec![E::int(0); k]; k];
    for i in 0..k {
        for j in 0..k {
            mtx[i][j] = subst_n(&basis[j], i as i64);
        }
    }
    let rhs: Vec<E> = (0..k)
        .map(|i| initials.get(i).cloned().unwrap_or(E::int(0)))
        .collect();
    let coeffs = gauss_solve(mtx, rhs).unwrap_or_else(|| vec![E::Symbol("C?".into()); k]);
    // construct closed form sum_j C_j * basis_j(n)
    let terms: Vec<E> = basis
        .into_iter()
        .enumerate()
        .map(|(j, b)| (coeffs[j].clone() * b).simplify())
        .collect();
    E::add(terms).simplify()
}

pub(super) fn gauss_solve(mut a: Vec<Vec<E>>, mut b: Vec<E>) -> Option<Vec<E>> {
    let n = a.len();
    for col in 0..n {
        // find pivot row
        let mut pivot = col;
        while pivot < n && a[pivot][col].is_zero() {
            pivot += 1;
        }
        if pivot == n {
            return None;
        }
        if pivot != col {
            a.swap(pivot, col);
            b.swap(pivot, col);
        }
        // normalize row
        let piv = a[col][col].clone();
        for j in col..n {
            a[col][j] = (a[col][j].clone() / piv.clone()).simplify();
        }
        b[col] = (b[col].clone() / piv).simplify();
        // eliminate
        for row in 0..n {
            if row == col {
                continue;
            }
            if a[row][col].is_zero() {
                continue;
            }
            let factor = a[row][col].clone();
            for j in col..n {
                a[row][j] = (a[row][j].clone() - (factor.clone() * a[col][j].clone()).simplify())
                    .simplify();
            }
            b[row] = (b[row].clone() - (factor * b[col].clone()).simplify()).simplify();
        }
    }
    Some(b)
}
