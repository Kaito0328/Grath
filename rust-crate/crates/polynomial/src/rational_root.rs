use crate::core::Polynomial;
use algebraic::rational::Rational;

// ---- Helper: find a rational root using integer scaling ----
pub(crate) fn find_one_rational_root(p: &Polynomial<Rational>) -> Option<Rational> {
    if p.deg() <= 0 {
        return None;
    }
    let mut lcm: u64 = 1;
    for c in &p.coeffs {
        lcm = lcm_u64(lcm, c.denom());
    }
    let mut ints: Vec<i64> = Vec::with_capacity(p.coeffs.len());
    for c in &p.coeffs {
        let m = (lcm / c.denom()) as i64;
        ints.push(c.numer() * m);
    }
    let a0 = *ints.first().unwrap_or(&0);
    let an = *ints.last().unwrap_or(&0);
    if an == 0 {
        return None;
    }
    let pd = divisors_i64(a0.abs());
    let qd = divisors_i64(an.abs());
    for &pnum in &pd {
        for &qden in &qd {
            for sign in [1i64, -1i64] {
                let n = sign * pnum;
                // Avoid using try_new in loop directly if possible or unwrap simply as we know qden > 0
                let cand = Rational::try_new(n, qden as i64).unwrap();
                if p.eval(cand).is_zero() {
                    return Some(cand);
                }
            }
        }
    }
    None
}

fn lcm_u64(a: u64, b: u64) -> u64 {
    a / gcd_u64(a, b) * b
}
fn gcd_u64(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

fn divisors_i64(n: i64) -> Vec<i64> {
    let mut v = Vec::new();
    if n == 0 {
        return vec![0];
    }
    let nn = n as i64;
    let mut i = 1i64;
    while (i as i128) * (i as i128) <= (nn as i128) {
        if nn % i == 0 {
            v.push(i);
            let j = nn / i;
            if j != i {
                v.push(j);
            }
        }
        i += 1;
    }
    v.sort();
    v
}
