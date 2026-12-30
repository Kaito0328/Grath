use super::*;
use crate::rational_root::find_one_rational_root;

// Factor denominator over rational linear factors: returns Vec<(r, mult)> and leftover polynomial
pub(super) fn factor_over_rationals(mut den: Polynomial<R>) -> (Vec<(R, usize)>, Polynomial<R>) {
    let mut factors: Vec<(R, usize)> = Vec::new();
    loop {
        if den.deg() <= 0 {
            break;
        }
        if let Some(r) = find_one_rational_root(&den) {
            // count multiplicity by repeated division
            let mut mult = 0usize;
            let lin = Polynomial::new(vec![-r.clone(), R::from_int(1)]);
            let mut cur = den.clone();
            loop {
                let (q, rmd) = cur.div_rem(&lin);
                if rmd.is_zero() {
                    mult += 1;
                    cur = q;
                } else {
                    break;
                }
                if cur.deg() <= 0 {
                    break;
                }
            }
            den = cur;
            // merge if same root already in list
            let mut merged = false;
            for (rr, mm) in factors.iter_mut() {
                if rr == &r {
                    *mm += mult;
                    merged = true;
                    break;
                }
            }
            if !merged {
                factors.push((r, mult));
            }
            continue;
        }
        break;
    }
    (factors, den)
}
