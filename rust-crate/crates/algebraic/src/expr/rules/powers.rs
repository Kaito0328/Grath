use super::*;

// --- Helper: merge Pow terms with identical rational exponents ---
pub fn merge_same_exponent_pows(factors: Vec<SymbolicExpr>) -> Vec<SymbolicExpr> {
    // Collect groups: exponent (Rational) -> Vec<base>
    let mut groups: HashMap<(i64, u64), Vec<SymbolicExpr>> = HashMap::new();
    let mut others: Vec<SymbolicExpr> = Vec::new();
    for f in factors.into_iter() {
        if let SymbolicExpr::Pow(b, e) = f {
            if let SymbolicExpr::Rational(r) = *e.clone() {
                groups
                    .entry((r.numer(), r.denom()))
                    .or_default()
                    .push((*b).clone());
                continue;
            }
            others.push(SymbolicExpr::Pow(b, e));
        } else {
            others.push(f);
        }
    }
    for ((num, den), bases) in groups.into_iter() {
        if bases.len() == 1 {
            // put back as was
            others.push(SymbolicExpr::Pow(
                Box::new(bases[0].clone()),
                Box::new(SymbolicExpr::rational(num, den as i64)),
            ));
        } else {
            // combine bases by multiplication then pow once
            let combined = SymbolicExpr::mul(bases);
            others.push(SymbolicExpr::pow(
                combined,
                SymbolicExpr::rational(num, den as i64),
            ));
        }
    }
    others
}

// Group identical factors and convert repeats to integer powers: x*x -> x^2
pub fn combine_identical_factors_to_pow(factors: Vec<SymbolicExpr>) -> Vec<SymbolicExpr> {
    use std::collections::BTreeMap;
    let mut map: BTreeMap<String, (SymbolicExpr, i64)> = BTreeMap::new();
    let mut others: Vec<SymbolicExpr> = Vec::new();
    for f in factors.into_iter() {
        // Do not combine rational scalars here; they are already merged in mul()
        match &f {
            SymbolicExpr::Rational(_) => {
                others.push(f);
            }
            _ => {
                let k = key_string(&f);
                map.entry(k)
                    .and_modify(|e| e.1 += 1)
                    .or_insert((f.clone(), 1));
            }
        }
    }
    let mut out: Vec<SymbolicExpr> = Vec::new();
    // push combined
    for (_, (base, count)) in map.into_iter() {
        if count <= 1 {
            out.push(base);
        } else {
            out.push(SymbolicExpr::pow(base, SymbolicExpr::int(count)));
        }
    }
    // append others (rationals)
    out.extend(others);
    out
}

// --- Helper: positive rational k-th root factor extraction (k=2,3,4) ---
pub fn simplify_positive_rational_kth_root(r: Rational, k: u64) -> SymbolicExpr {
    debug_assert!(r.numer() > 0);
    let numer = r.numer() as u64;
    let denom = r.denom();
    let (out_num, in_num) = extract_kth_power_parts(numer, k);
    let (out_den, in_den) = extract_kth_power_parts(denom, k);
    let mut outside = Rational::new(out_num as i64, out_den as i64);
    outside.normalize();
    if in_num == 1 && in_den == 1 {
        return SymbolicExpr::Rational(outside.simplified());
    }
    let inside_rat = Rational::new(in_num as i64, in_den as i64);
    let inside_expr = SymbolicExpr::Rational(inside_rat);
    let exp = SymbolicExpr::rational(1, k as i64);
    let root_inside = SymbolicExpr::Pow(Box::new(inside_expr), Box::new(exp));
    if outside.is_one() {
        root_inside
    } else {
        SymbolicExpr::mul(vec![
            SymbolicExpr::Rational(outside.simplified()),
            root_inside,
        ])
    }
}

pub fn extract_kth_power_parts(mut n: u64, k: u64) -> (u64, u64) {
    if n <= 1 {
        return (1, n);
    }
    let mut outside = 1u64;
    let mut inside = 1u64;
    let mut p = 2u64;
    while p * p <= n {
        if n.is_multiple_of(p) {
            let mut cnt = 0;
            while n.is_multiple_of(p) {
                n /= p;
                cnt += 1;
            }
            outside *= p.pow((cnt / k) as u32);
            let rem = cnt % k;
            if rem > 0 {
                inside *= p.pow(rem as u32);
            }
        };
        p += if p == 2 { 1 } else { 2 };
    }
    if n > 1 {
        inside *= n;
    }
    (outside, inside)
}
