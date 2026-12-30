use super::*;

struct Relation {
    x: BigInt,
    exponents: Vec<u32>,
}

pub fn quadratic_sieve(n: &BigInt) -> Option<BigInt> {
    let bits = n.bits();
    let bound = if bits < 30 {
        100
    } else if bits < 60 {
        1000
    } else {
        5000
    };
    let factor_base = build_factor_base(n, bound);
    let m = (bound as i64 * 30).clamp(5000, 100000);

    let sqrt_n = n.sqrt();
    let mut sieve_array = vec![0.0f64; (2 * m + 1) as usize];
    for i in 0..sieve_array.len() {
        let z = i as i64 - m;
        let x = &sqrt_n + BigInt::from(z);
        let val = (&x * &x - n).abs();
        sieve_array[i] = (val.bits() as f64).max(1.0);
    }

    perform_sieving(&mut sieve_array, &factor_base, n, &sqrt_n, m);
    let relations = collect_smooth_relations(
        &sieve_array,
        &factor_base,
        n,
        &sqrt_n,
        m,
        factor_base.len() + 10,
    );

    if relations.len() <= factor_base.len() {
        return None;
    }

    let combos = solve_linear_algebra(&relations, factor_base.len());
    for combo in combos {
        if let Some(f) = find_factor(n, &combo, &relations, &factor_base) {
            return Some(f);
        }
    }
    None
}

fn build_factor_base(n: &BigInt, bound: u64) -> Vec<u64> {
    let mut base = vec![2u64];
    for p in 3..=bound {
        if is_prime(p) && is_quadratic_residue(n, p) {
            base.push(p);
        }
    }
    base
}

fn is_quadratic_residue(n: &BigInt, p: u64) -> bool {
    if p == 2 {
        return true;
    }
    let res = n.modpow(&BigInt::from((p - 1) / 2), &BigInt::from(p));
    res.is_one()
}

fn perform_sieving(sieve: &mut [f64], base: &[u64], n: &BigInt, sqrt_n: &BigInt, m: i64) {
    for &p in base {
        let p_bi = BigInt::from(p);
        let log_p = (p as f64).log2();
        if let Some((s1, s2)) = solve_square_roots(n, p) {
            for s in [s1, s2] {
                let rem = (&s - (sqrt_n % &p_bi) + &p_bi) % &p_bi;
                let mut z = -m + (rem.to_i64().unwrap() - (-m % p as i64) + p as i64) % p as i64;
                while z <= m {
                    let idx = (z + m) as usize;
                    if idx < sieve.len() {
                        sieve[idx] -= log_p;
                    }
                    z += p as i64;
                }
            }
        }
    }
}

fn solve_square_roots(n: &BigInt, p: u64) -> Option<(BigInt, BigInt)> {
    if p == 2 {
        return Some((BigInt::one(), BigInt::one()));
    }
    let n_mod = (n % p).to_u64().unwrap();
    if n_mod == 0 {
        return Some((BigInt::zero(), BigInt::zero()));
    }

    // Tonelli-Shanks
    let mut q = p - 1;
    let mut s = 0u32;
    while q % 2 == 0 {
        q /= 2;
        s += 1;
    }

    let mut z = 2;
    while BigInt::from(z).modpow(&BigInt::from((p - 1) / 2), &BigInt::from(p))
        != BigInt::from(p - 1)
    {
        z += 1;
    }

    let mut m = s;
    let mut c = BigInt::from(z).modpow(&BigInt::from(q), &BigInt::from(p));
    let mut t = BigInt::from(n_mod).modpow(&BigInt::from(q), &BigInt::from(p));
    let mut r = BigInt::from(n_mod).modpow(&BigInt::from((q + 1) / 2), &BigInt::from(p));

    while !t.is_one() {
        let mut i = 1;
        let mut temp = (&t * &t) % p;
        while !temp.is_one() {
            temp = (&temp * &temp) % p;
            i += 1;
            if i == m {
                return None;
            }
        }
        let b = c.modpow(&BigInt::from(1u64 << (m - i - 1)), &BigInt::from(p));
        m = i;
        c = (&b * &b) % p;
        t = (&t * &c) % p;
        r = (&r * &b) % p;
    }
    Some((r.clone(), BigInt::from(p) - r))
}

fn collect_smooth_relations(
    sieve: &[f64],
    base: &[u64],
    n: &BigInt,
    sqrt_n: &BigInt,
    m: i64,
    desired: usize,
) -> Vec<Relation> {
    let mut rels = Vec::new();
    let mut threshold = 2.0; // Heuristic
    for (i, &val) in sieve.iter().enumerate() {
        if val < threshold {
            let z = i as i64 - m;
            let x = sqrt_n + BigInt::from(z);
            let mut y = (&x * &x - n).abs();
            let mut exps = vec![0u32; base.len()];
            for (j, &p) in base.iter().enumerate() {
                let p_bi = BigInt::from(p);
                while (&y % &p_bi).is_zero() {
                    y /= &p_bi;
                    exps[j] += 1;
                }
            }
            if y.is_one() {
                rels.push(Relation { x, exponents: exps });
                if rels.len() >= desired {
                    break;
                }
            }
        }
    }
    rels
}

fn solve_linear_algebra(rels: &[Relation], num_primes: usize) -> Vec<Vec<usize>> {
    let rows = num_primes;
    let cols = rels.len();
    let mut data = Vec::with_capacity(rows * cols);
    for r in 0..rows {
        for rel in rels {
            data.push(GF2::new((rel.exponents[r] & 1) as i64));
        }
    }
    let mat = Matrix::new(rows, cols, data).unwrap();
    let rref = mat.rref().unwrap();
    let basis = rref.find_kernel_basis_from_rref().unwrap();

    basis
        .into_iter()
        .map(|v| {
            v.iter()
                .enumerate()
                .filter(|(_, x)| !x.is_zero())
                .map(|(idx, _)| idx)
                .collect()
        })
        .collect()
}

fn find_factor(n: &BigInt, combo: &[usize], rels: &[Relation], base: &[u64]) -> Option<BigInt> {
    let mut x_prod = BigInt::one();
    let mut e_sum = vec![0u32; base.len()];
    for &idx in combo {
        x_prod = (x_prod * &rels[idx].x) % n;
        for (j, &e) in rels[idx].exponents.iter().enumerate() {
            e_sum[j] += e;
        }
    }
    let mut y_prod = BigInt::one();
    for (j, &e) in e_sum.iter().enumerate() {
        let p = BigInt::from(base[j]);
        y_prod = (y_prod * p.modpow(&BigInt::from(e / 2), n)) % n;
    }
    let g = (x_prod - y_prod).abs().gcd(n);
    if g > BigInt::one() && &g < n {
        Some(g)
    } else {
        None
    }
}
