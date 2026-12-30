use super::*;

#[derive(Clone, Debug)]
enum UnknownDesc {
    Lin { r: R, j: usize },            // A_{j}/(x - r)^j (r は有理根のみ)
    QuadBeta { qi: usize, j: usize },  // β_{qi,j} for (β x + γ)/Q_qi^j
    QuadGamma { qi: usize, j: usize }, // γ_{qi,j} for (β x + γ)/Q_qi^j
}

pub(super) fn pfe_via_linear_system(
    num: &Polynomial<R>,
    den: &Polynomial<R>,
    poly_part: &Polynomial<R>,
    linear_factors: &Vec<(R, usize)>,
    quads: &Vec<(Polynomial<R>, usize)>,
) -> Option<E> {
    let rows = (den.deg() as usize).max(0);
    if rows == 0 {
        return Some(poly_part.eval_expr(E::Symbol("x".into())));
    }

    // Build unknown list
    let mut unknowns: Vec<UnknownDesc> = Vec::new();
    for (r, m) in linear_factors.iter() {
        for j in 1..=*m {
            unknowns.push(UnknownDesc::Lin { r: r.clone(), j });
        }
    }
    for (qi, (_q, m)) in quads.iter().enumerate() {
        for j in 1..=*m {
            unknowns.push(UnknownDesc::QuadBeta { qi, j });
            unknowns.push(UnknownDesc::QuadGamma { qi, j });
        }
    }
    let mcols = unknowns.len();
    if mcols == 0 {
        // no proper part
        return Some(poly_part.eval_expr(E::Symbol("x".into())));
    }
    // Build matrix A (rows x mcols) and vector b (rows)
    let mut a: Vec<Vec<R>> = vec![vec![R::from_int(0); mcols]; rows];
    let mut b: Vec<R> = vec![R::from_int(0); rows];

    // Compute target polynomial: remainder R(x) = num(x)
    let rem = num.clone();
    for k in 0..rows {
        b[k] = rem.get(k);
    }

    // Precompute columns
    for (col, desc) in unknowns.iter().enumerate() {
        match desc {
            UnknownDesc::Lin { r, j } => {
                let lin = Polynomial::new(vec![-r.clone(), R::from_int(1)]);
                let linp = pow_poly(&lin, *j);
                let base = poly_div_exact(den, &linp)?; // D/(x-r)^j
                                                        // Column = coefficients of base
                for k in 0..rows {
                    a[k][col] = base.get(k);
                }
            }
            UnknownDesc::QuadBeta { qi, j } => {
                let (q, _qm) = &quads[*qi];
                let qp = pow_poly(q, *j);
                let base = poly_div_exact(den, &qp)?; // D/Q^j
                                                      // multiply by x: shift coefficients up by 1
                for k in 0..rows {
                    a[k][col] = if k == 0 {
                        R::from_int(0)
                    } else {
                        base.get(k - 1)
                    };
                }
            }
            UnknownDesc::QuadGamma { qi, j } => {
                let (q, _m) = &quads[*qi];
                let qp = pow_poly(q, *j);
                let base = poly_div_exact(den, &qp)?;
                for k in 0..rows {
                    a[k][col] = base.get(k);
                }
            }
        }
    }

    // Solve A x = b over R
    let sol = solve_linear_rational(a, b)?;

    // Assemble expression: poly_part + sum terms
    let x = E::Symbol("x".into());
    let mut terms: Vec<E> = Vec::new();
    // polynomial part first
    terms.push(poly_part.eval_expr(x.clone()));

    let mut idx = 0;
    for desc in unknowns.into_iter() {
        let coeff = sol[idx].clone();
        idx += 1;
        match desc {
            UnknownDesc::Lin { r, j } => {
                if coeff.is_zero() {
                    continue;
                }
                let c_e = E::Rational(coeff.simplified());
                let base = (x.clone() + E::Rational((-r).simplified())).simplify();
                let term = (c_e * E::pow(base, E::int(-(j as i64)))).simplify();
                terms.push(term);
            }
            UnknownDesc::QuadBeta { qi, j } => {
                if coeff.is_zero() {
                    continue;
                }
                let (q, _m) = &quads[qi];
                let q_expr = q.eval_expr(x.clone());
                let beta = E::Rational(coeff.simplified());
                let pow_q = E::pow(q_expr, E::int(-(j as i64)));
                terms.push((beta * x.clone() * pow_q.clone()).simplify());
            }
            UnknownDesc::QuadGamma { qi, j } => {
                if coeff.is_zero() {
                    continue;
                }
                let (q, _m) = &quads[qi];
                let q_expr = q.eval_expr(x.clone());
                let gamma = E::Rational(coeff.simplified());
                let pow_q = E::pow(q_expr, E::int(-(j as i64)));
                terms.push((gamma * pow_q).simplify());
            }
        }
    }
    Some(E::add(terms).simplify())
}

fn solve_linear_rational(mut a: Vec<Vec<R>>, mut b: Vec<R>) -> Option<Vec<R>> {
    let n = a.len();
    if n == 0 {
        return Some(vec![]);
    }
    let m = a[0].len();
    let mut row = 0usize;
    for col in 0..m {
        // find pivot
        let mut piv = None;
        for r in row..n {
            if !a[r][col].is_zero() {
                piv = Some(r);
                break;
            }
        }
        if let Some(piv_row) = piv {
            if piv_row != row {
                a.swap(piv_row, row);
                b.swap(piv_row, row);
            }
            // normalize
            let piv_val = a[row][col].clone();
            let inv = R::from_int(1) / piv_val;
            for c in col..m {
                a[row][c] = a[row][c].clone() * inv.clone();
            }
            b[row] = b[row].clone() * inv.clone();
            // eliminate other rows
            for r in 0..n {
                if r == row {
                    continue;
                }
                let factor = a[r][col].clone();
                if factor.is_zero() {
                    continue;
                }
                for c in col..m {
                    a[r][c] = a[r][c].clone() - factor.clone() * a[row][c].clone();
                }
                b[r] = b[r].clone() - factor * b[row].clone();
            }
            row += 1;
            if row == n {
                break;
            }
        }
    }
    // read solution from the (reduced) matrix without relying on exact equality
    // For each row, take the first non-zero column as pivot and assign its solution from b[r]
    let mut x = vec![R::from_int(0); m];
    for r in 0..n {
        let mut pc: Option<usize> = None;
        for c in 0..m {
            if !a[r][c].is_zero() {
                pc = Some(c);
                break;
            }
        }
        if let Some(c) = pc {
            x[c] = b[r].clone();
        }
    }
    Some(x)
}
