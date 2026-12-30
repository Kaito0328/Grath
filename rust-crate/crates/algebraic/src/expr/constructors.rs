use super::*;

impl SymbolicExpr {
    pub fn add(terms: Vec<SymbolicExpr>) -> SymbolicExpr {
        // flatten & collect rationals
        let mut flat: Vec<SymbolicExpr> = Vec::with_capacity(terms.len());
        let mut acc_r: Option<Rational> = None;
        for t in terms.into_iter() {
            match t {
                SymbolicExpr::Add(inner) => {
                    for x in inner {
                        match x {
                            SymbolicExpr::Rational(r) => {
                                acc_r = Some(match acc_r {
                                    Some(a) => a + r,
                                    None => r,
                                });
                            }
                            other => flat.push(other),
                        }
                    }
                }
                SymbolicExpr::Rational(r) => {
                    acc_r = Some(match acc_r {
                        Some(a) => a + r,
                        None => r,
                    });
                }
                other => flat.push(other),
            }
        }
        if let Some(r) = acc_r {
            if !r.is_zero() {
                flat.push(SymbolicExpr::Rational(r.simplified()));
            }
        }
        // remove zeros
        flat.retain(|e| !matches!(e, SymbolicExpr::Rational(r) if r.is_zero()));

        // combine like terms: a*x + b*x => (a+b)*x
        flat = rules::combine_like_terms(flat);

        // canonical order for deterministic formatting
        rules::sort_canonical(&mut flat);
        match flat.len() {
            0 => SymbolicExpr::int(0),
            1 => flat.into_iter().next().unwrap(),
            _ => SymbolicExpr::Add(flat),
        }
    }

    pub fn mul(factors: Vec<SymbolicExpr>) -> SymbolicExpr {
        let mut flat: Vec<SymbolicExpr> = Vec::with_capacity(factors.len());
        let mut acc_r: Option<Rational> = None;
        for f in factors.into_iter() {
            match f {
                SymbolicExpr::Mul(inner) => {
                    for x in inner {
                        match x {
                            SymbolicExpr::Rational(r) => {
                                acc_r = Some(match acc_r {
                                    Some(a) => a * r,
                                    None => r,
                                });
                            }
                            other => flat.push(other),
                        }
                    }
                }
                SymbolicExpr::Rational(r) => {
                    if r.is_zero() {
                        return SymbolicExpr::int(0);
                    }
                    acc_r = Some(match acc_r {
                        Some(a) => a * r,
                        None => r,
                    });
                }
                other => flat.push(other),
            }
        }
        if let Some(r) = acc_r {
            if r.is_zero() {
                return SymbolicExpr::int(0);
            }
            if !r.is_one() {
                flat.push(SymbolicExpr::Rational(r.simplified()));
            }
        }
        flat.retain(|e| !matches!(e, SymbolicExpr::Rational(r) if r.is_one()));
        // canonical order
        rules::sort_canonical(&mut flat);
        match flat.len() {
            0 => SymbolicExpr::int(1),
            1 => flat.into_iter().next().unwrap(),
            _ => SymbolicExpr::Mul(flat),
        }
    }

    pub fn pow(base: SymbolicExpr, exp: SymbolicExpr) -> SymbolicExpr {
        // simplifications: x^1 = x, x^0 = 1, 0^n=0 (n>0), 1^n=1
        if let SymbolicExpr::Rational(r) = &exp {
            if r.is_one() {
                return base;
            }
            if r.is_zero() {
                return SymbolicExpr::int(1);
            }
        }
        if let SymbolicExpr::Rational(r) = &base {
            if r.is_zero() {
                return SymbolicExpr::int(0);
            }
            if r.is_one() {
                return SymbolicExpr::int(1);
            }
        }
        match (&base, &exp) {
            // Evaluate rational^integer exactly (including negative exponents)
            (SymbolicExpr::Rational(b), SymbolicExpr::Rational(e)) if e.denom() == 1 => {
                let k = e.numer();
                // fast paths
                if k == 1 {
                    return SymbolicExpr::Rational(*b);
                }
                if k == 0 {
                    return SymbolicExpr::int(1);
                }
                // exponentiation by squaring
                fn rat_pow(
                    base: crate::rational::Rational,
                    mut exp: i64,
                ) -> crate::rational::Rational {
                    let mut result = crate::rational::Rational::from_int(1);
                    let mut b = base;
                    while exp > 0 {
                        if (exp & 1) == 1 {
                            result = result * b;
                        }
                        exp >>= 1;
                        if exp > 0 {
                            b = b * b;
                        }
                    }
                    result
                }
                if k > 0 {
                    let rp = rat_pow(*b, k);
                    SymbolicExpr::Rational(rp.simplified())
                } else {
                    let rp = rat_pow(*b, -k);
                    SymbolicExpr::Rational(
                        (crate::rational::Rational::from_int(1) / rp).simplified(),
                    )
                }
            }
            (SymbolicExpr::Pow(inner_b, inner_e), SymbolicExpr::Rational(er))
                if matches!(**inner_e, SymbolicExpr::Rational(_)) =>
            {
                // (b^a)^c => b^(a*c)
                if let SymbolicExpr::Rational(a_r) = &**inner_e {
                    let mut prod = *a_r * *er;
                    prod.normalize();
                    return SymbolicExpr::pow((**inner_b).clone(), SymbolicExpr::Rational(prod));
                }
                SymbolicExpr::Pow(Box::new(base), Box::new(exp))
            }
            (SymbolicExpr::Rational(r), SymbolicExpr::Rational(e)) => {
                // k-th root simplification for positive rational base r^ (1/k), k in {2,3,4}
                if e.numer() == 1 && r.numer() > 0 {
                    let k = e.denom();
                    if k == 2 || k == 3 || k == 4 {
                        // supported
                        return rules::simplify_positive_rational_kth_root(*r, k);
                    }
                }
                SymbolicExpr::Pow(Box::new(base), Box::new(exp))
            }
            _ => SymbolicExpr::Pow(Box::new(base), Box::new(exp)),
        }
    }

    pub fn sqrt(self) -> SymbolicExpr {
        SymbolicExpr::pow(self, SymbolicExpr::rational(1, 2))
    }

    pub fn sqrt2() -> SymbolicExpr {
        // example helper
        SymbolicExpr::pow(SymbolicExpr::int(2), SymbolicExpr::rational(1, 2))
    }
}
