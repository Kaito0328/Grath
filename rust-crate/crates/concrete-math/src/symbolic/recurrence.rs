use algebraic::{complex::SymbolicComplex as C, expr::SymbolicExpr as E, rational::Rational as R};
use num_traits::{One, Zero};
use polynomial::core::Polynomial;

// Public API: solve homogeneous linear recurrence with rational coefficients (order 1 or 2)
// Form: a_n + c1 a_{n-1} + c2 a_{n-2} = 0
// coeffs = [c1] or [c1, c2]; initials = [a0] or [a0, a1]

fn r_to_e(x: &R) -> E {
    E::Rational(x.clone())
}

pub fn solve_homogeneous(coeffs: Vec<R>, initials: Vec<E>) -> E {
    // まず、生成関数→有理関数→PFE（単純極のみ）から閉形式を構成するルートを試みる
    if let Some(expr) = solve_homogeneous_via_rf_pfe(&coeffs, &initials) {
        return expr;
    }
    match coeffs.len() {
        0 => E::int(0),
        1 => solve_order1(&coeffs[0], initials.get(0).cloned().unwrap_or(E::int(0))),
        2 => solve_order2(&coeffs[0], &coeffs[1], &initials),
        _ => solve_order_k_distinct_real(&coeffs, &initials),
    }
}

/// Experimental: Solve homogeneous recurrence allowing complex roots (scaffold API)
/// - If all characteristic roots are real, delegates to `solve_homogeneous` and returns Ok(expr).
/// - If any complex root appears (non-zero imaginary), returns Err explaining that complex roots
///   are not yet supported in real SymbolicExpr form. Future work: convert conjugate pairs into
///   real basis r^n (A cos(nθ) + B sin(nθ)).
pub fn solve_homogeneous_complex(coeffs: Vec<R>, initials: Vec<E>) -> Result<E, String> {
    if has_complex_roots(&coeffs) {
        return Err("complex characteristic roots are not yet supported in real SymbolicExpr; consider using a real-form (cos/sin) basis in a future update".into());
    }
    Ok(solve_homogeneous(coeffs, initials))
}

fn has_complex_roots(coeffs: &[R]) -> bool {
    if coeffs.is_empty() {
        return false;
    }
    let p = characteristic_polynomial(coeffs);
    let roots = p.find_roots_symbolic();
    for z in roots {
        if z.im.to_string() != "0" {
            return true;
        }
    }
    false
}

// --- Complex-root full solution in complex-sum form ---
// Returns (roots, coeffs) such that a_n = sum_j coeffs[j] * (roots[j])^n
pub fn solve_homogeneous_complex_sum(coeffs: Vec<R>, initials: Vec<E>) -> Option<(Vec<C>, Vec<C>)> {
    let k = coeffs.len();
    if k == 0 {
        return Some((vec![], vec![]));
    }
    let p = characteristic_polynomial(&coeffs);
    let roots = p.find_roots_symbolic();
    if roots.len() != k {
        return None;
    }
    // Build Vandermonde-like matrix M[i][j] = r_j^i (complex), i=0..k-1
    let mut mtx: Vec<Vec<C>> = vec![vec![C::zero(); k]; k];
    for i in 0..k {
        for j in 0..k {
            mtx[i][j] = complex_pow_int(roots[j].clone(), i as u32);
        }
    }
    // RHS: initials as complex
    let rhs: Vec<C> = (0..k)
        .map(|i| C::from_real(initials.get(i).cloned().unwrap_or(E::int(0))))
        .collect();
    let coeffs = gauss_solve_complex(mtx, rhs)?;
    Some((roots, coeffs))
}

pub fn eval_complex_sum(roots: &Vec<C>, coeffs: &Vec<C>, n: i64) -> C {
    let mut acc = C::zero();
    let nn = if n < 0 { 0 } else { n as u32 };
    for j in 0..roots.len() {
        let term = coeffs[j].clone() * complex_pow_int(roots[j].clone(), nn);
        acc = acc + term;
    }
    acc
}

fn complex_pow_int(base: C, exp: u32) -> C {
    if exp == 0 {
        return C::one();
    }
    let mut result = C::one();
    let mut b = base.clone();
    let mut e = exp;
    while e > 0 {
        if (e & 1) == 1 {
            result = result * b.clone();
        }
        e >>= 1;
        if e > 0 {
            b = b.clone() * b;
        }
    }
    result
}

fn gauss_solve_complex(mut a: Vec<Vec<C>>, mut b: Vec<C>) -> Option<Vec<C>> {
    let n = a.len();
    for col in 0..n {
        // find pivot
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
        // normalize
        let piv = a[col][col].clone();
        for j in col..n {
            a[col][j] = a[col][j].clone() / piv.clone();
        }
        b[col] = b[col].clone() / piv;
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
                a[row][j] = a[row][j].clone() - factor.clone() * a[col][j].clone();
            }
            b[row] = b[row].clone() - factor * b[col].clone();
        }
    }
    Some(b)
}

fn solve_order1(c1: &R, a0: E) -> E {
    // a_n = (-c1)^n * a0
    let base = r_to_e(&(-c1.clone()));
    let n = E::Symbol("n".into());
    (E::pow(base, n) * a0).simplify()
}

fn solve_order2(c1: &R, c2: &R, initials: &Vec<E>) -> E {
    let a0 = initials.get(0).cloned().unwrap_or(E::int(0));
    let a1 = initials.get(1).cloned().unwrap_or(E::int(0));
    // roots: r = (-c1 ± sqrt(c1^2 - 4 c2))/2
    let c1e = r_to_e(c1);
    let c2e = r_to_e(c2);
    let four = E::int(4);
    let disc = (c1e.clone() * c1e.clone()
        + E::mul(vec![E::int(-1), four.clone(), c2e.clone()]).simplify())
    .simplify();
    let sqrt_disc = E::pow(disc, E::rational(1, 2)).simplify();
    let two = E::int(2);
    let minus_c1 = (E::int(-1) * c1e.clone()).simplify();
    let r1 = ((minus_c1.clone() + sqrt_disc.clone()) / two.clone()).simplify();
    let r2 = ((minus_c1 - sqrt_disc.clone()) / two.clone()).simplify();
    let n = E::Symbol("n".into());
    // distinct vs repeated
    if (sqrt_disc.clone().simplify()).to_string() != "0" {
        // A = (a1 - a0 r2)/(r1 - r2); B = (a0 r1 - a1)/(r1 - r2)
        let denom = (r1.clone() - r2.clone()).simplify();
        let a = ((a1.clone() - (a0.clone() * r2.clone()).simplify()) / denom.clone()).simplify();
        let b = (((a0.clone() * r1.clone()).simplify() - a1.clone()) / denom).simplify();
        (a * E::pow(r1, n.clone()) + b * E::pow(r2, n)).simplify()
    } else {
        // repeated root r; a_n = (A + B n) r^n
        let r = r1; // == r2
        let a = a0.clone();
        let b = ((a1 - a0.clone() * r.clone()) / r.clone()).simplify();
        ((a + b.clone() * n.clone()).simplify() * E::pow(r, n)).simplify()
    }
}

// Substitute n -> value in a SymbolicExpr and simplify
pub fn subst_n(e: &E, n: i64) -> E {
    match e {
        E::Rational(_) => e.clone(),
        E::Symbol(s) => {
            if s == "n" {
                E::int(n)
            } else {
                e.clone()
            }
        }
        E::Add(v) => E::add(v.iter().map(|x| subst_n(x, n)).collect()).simplify(),
        E::Mul(v) => E::mul(v.iter().map(|x| subst_n(x, n)).collect()).simplify(),
        E::Pow(b, ex) => E::pow(subst_n(b, n), subst_n(ex, n)).simplify(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solve_homogeneous_simple() {
        // a_n = 3 a_{n-1} - 2 a_{n-2} => a_n - 3a_{n-1} + 2a_{n-2} = 0
        // coeffs = [-3, 2]
        // initials = [1, 3]  => a_0=1, a_1=3
        // sol: a_n = 2^{n+1} - 1
        let coeffs = vec![R::from_int(-3), R::from_int(2)];
        let initials = vec![E::int(1), E::int(3)];
        let sol = solve_homogeneous(coeffs, initials);
        println!("Simple homogeneous sol: {}", sol);
        // a_2 = 2*3 - 1 = 7
        assert_eq!(
            sol.clone()
                .substitute("n", &E::int(2))
                .simplify()
                .to_string(),
            "7"
        );
        assert_eq!(sol.substitute("n", &E::int(3)).simplify().to_string(), "15");
    }

    #[test]
    fn test_solve_non_homogeneous() {
        // a_n = 2 a_{n-1} + n
        // a_n - 2 a_{n-1} = n
        // coeffs = [-2]
        // initials = [0] => a_0 = 0
        // a_1 = 2*0 + 1 = 1
        // a_2 = 2*1 + 2 = 4
        // p = [0, 1] (P(n) = n), q = 1
        let coeffs = vec![R::from_int(-2)];
        let initials = vec![E::int(0)];
        let p = vec![E::int(0), E::int(1)];
        let q = R::from_int(1);
        let sol = solve_inhomogeneous_arith_geom(coeffs, initials, p, q);
        println!("Non-homogeneous sol: {}", sol);
        assert_eq!(
            sol.clone()
                .substitute("n", &E::int(1))
                .simplify()
                .to_string(),
            "1"
        );
        assert_eq!(sol.substitute("n", &E::int(2)).simplify().to_string(), "4");
    }
}

mod forcing;
pub use forcing::*;
mod polynomial_forcing;
pub use polynomial_forcing::*;
mod characteristic;
use characteristic::*;
mod partial_fractions;
use partial_fractions::*;
