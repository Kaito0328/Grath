use super::*;

// ---- Quadratic chain detection ----
// Returns Some((Q, mult)) if leftover is either degree 0 or a single quadratic factor to some power.
// If leftover has multiple distinct quadratic factors or higher irreducible factors, returns Some(None)
// represented by returning Some((Q,m)) from caller’s perspective via Option<Option<...>> pattern above.
pub(super) fn detect_single_quadratic_chain(
    leftover: &Polynomial<R>,
) -> Option<Option<(Polynomial<R>, usize)>> {
    if leftover.deg() <= 0 {
        return Some(None);
    }
    if leftover.deg() == 2 {
        return Some(Some((leftover.clone(), 1)));
    }
    // Try to detect Q^m via gcd(f, f')
    let mut mult = 0usize;
    let deriv = differentiate_poly(leftover);
    let mut g = Polynomial::gcd(leftover, &deriv);
    if g.deg() < 2 {
        return None;
    } // cannot identify a quadratic factor reliably
      // Normalize g to quadratic if higher degree (rare here)
    if g.deg() > 2 {
        // Try to peel until quadratic by repeated gcd steps
        let mut gg = g.clone();
        loop {
            let dgg = differentiate_poly(&gg);
            let gg2 = Polynomial::gcd(&gg, &dgg);
            if gg2.deg() == 2 {
                g = gg2;
                break;
            }
            if gg2.deg() < 2 {
                return None;
            }
            gg = gg2;
        }
    }
    // Count multiplicity of g in f
    let mut cur = leftover.clone();
    loop {
        let (q, r) = cur.div_rem(&g);
        if r.is_zero() {
            mult += 1;
            cur = q;
        } else {
            break;
        }
        if cur.deg() < 2 {
            break;
        }
    }
    // After removing g^mult, ensure nothing else with degree >= 2 remains
    if cur.deg() >= 2 {
        return None;
    }
    Some(Some((g, mult)))
}

// 特化検出: f(x) が 4次で x^4 + a x^2 + b の形なら、(x^2 + c1)(x^2 + c2) に因数分解
// c1, c2 は t^2 - a t + b = 0 の解（有理数）である必要がある。
pub(super) fn detect_quadratics_even_quartic(
    leftover: &Polynomial<R>,
) -> Option<Vec<(Polynomial<R>, usize)>> {
    if leftover.deg() != 4 {
        return None;
    }
    let a4 = leftover.get(4);
    let a3 = leftover.get(3);
    let a2 = leftover.get(2);
    let a1 = leftover.get(1);
    let a0 = leftover.get(0);
    if !a3.is_zero() || !a1.is_zero() {
        return None;
    }
    // 先頭係数が 1 でない場合は対象外（簡易実装）
    if !(a4 - R::from_int(1)).is_zero() {
        return None;
    }
    // t^2 - a2 t + a0 = 0 を R 上で解く（判別式が平方数なら解は有理）
    // 判別式 Δ = a2^2 - 4 a0
    let delta = a2.clone() * a2.clone() - R::from_int(4) * a0.clone();
    // delta が完全平方の有理数か判定
    if let Some(s) = rational_sqrt(delta.clone()) {
        let two = R::from_int(2);
        let c1 = (a2.clone() + s.clone()) / two.clone();
        let c2 = (a2 - s) / two;
        // Q1 = x^2 + c1, Q2 = x^2 + c2
        let q1 = Polynomial::new(vec![c1, R::from_int(0), R::from_int(1)]);
        let q2 = Polynomial::new(vec![c2, R::from_int(0), R::from_int(1)]);
        return Some(vec![(q1, 1usize), (q2, 1usize)]);
    }
    None
}

// 有理数の平方根が再び有理数であるかを判定し、あれば返す
fn rational_sqrt(r: R) -> Option<R> {
    // r = n/d; |n| と d がともに平方数なら sqrt(r) は有理
    let n = r.numer();
    let d = r.denom() as i64;
    if n == 0 {
        return Some(R::from_int(0));
    }
    let an = n.abs() as u128;
    let ad = (d.abs()) as u128;
    let sn = (integer_sqrt(an))? as i64; // 完全平方でない場合 None
    let sd = (integer_sqrt(ad))? as i64;
    let sign = if n.signum() * d.signum() >= 0 { 1 } else { -1 };
    Some(R::new(sign * sn, sd).simplified())
}

fn integer_sqrt(x: u128) -> Option<u128> {
    // 整数平方根（完全平方のみ Some）
    let s = (x as f64).sqrt() as u128;
    if s * s == x {
        Some(s)
    } else {
        None
    }
}
