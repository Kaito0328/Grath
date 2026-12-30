use finite_field::gfp::GFp;
use linalg::Matrix;
use num_bigint::{BigInt, ToBigInt};
use num_integer::Integer;
use num_traits::{One, Signed, ToPrimitive, Zero};
use rand::thread_rng;
use rand::Rng;
use std::collections::BTreeMap;

type GF2 = GFp<2>;

#[inline]
fn modmul_u128(a: u128, b: u128, m: u128) -> u128 {
    ((a % m) * (b % m)) % m
}

#[inline]
fn modpow_u128(mut a: u128, mut e: u128, m: u128) -> u128 {
    let mut r = 1u128;
    while e > 0 {
        if e & 1 == 1 {
            r = modmul_u128(r, a, m);
        }
        a = modmul_u128(a, a, m);
        e >>= 1;
    }
    r
}

/// Miller-Rabin primality test for u64.
pub fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    if n == 2 || n == 3 {
        return true;
    }
    if n % 2 == 0 || n % 3 == 0 {
        return false;
    }
    let mut d = n - 1;
    let mut s = 0u32;
    while d % 2 == 0 {
        d /= 2;
        s += 1;
    }
    let bases: [u64; 7] = [2, 325, 9375, 28178, 450775, 9780504, 1795265022];
    'next_base: for &a in bases.iter() {
        let mut x = modpow_u128((a as u128) % (n as u128), d as u128, n as u128);
        if x == 1 || x == (n as u128 - 1) {
            continue;
        }
        for _ in 1..s {
            x = modmul_u128(x, x, n as u128);
            if x == n as u128 - 1 {
                continue 'next_base;
            }
        }
        return false;
    }
    true
}

fn gcd_u64(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        a %= b;
        std::mem::swap(&mut a, &mut b);
    }
    a
}

fn pollards_rho_split(n: u64) -> (u64, u64) {
    if n % 2 == 0 {
        return (2, n / 2);
    }
    let mut rng = thread_rng();
    let f = |x: u128, c: u128, m: u128| -> u128 { (modmul_u128(x, x, m) + c) % m };
    loop {
        let c = rng.gen_range(1u64..n - 1) as u128;
        let mut x = rng.gen_range(0u64..n) as u128;
        let mut y = x;
        let m = n as u128;
        let mut d = 1u64;
        while d == 1 {
            x = f(x, c, m);
            y = f(f(y, c, m), c, m);
            let diff = x.abs_diff(y);
            d = gcd_u64(diff as u64, n);
            if d == n {
                break;
            }
        }
        if d > 1 && d < n {
            return (d, n / d);
        }
    }
}

pub fn factorize(n: u64) -> BTreeMap<u64, u32> {
    let mut factors = BTreeMap::new();
    if n < 2 {
        return factors;
    }
    factorize_into(n, &mut factors);
    factors
}

fn factorize_into(n: u64, factors: &mut BTreeMap<u64, u32>) {
    if n == 1 {
        return;
    }
    if is_prime(n) {
        *factors.entry(n).or_insert(0) += 1;
        return;
    }
    let (a, b) = pollards_rho_split(n);
    factorize_into(a, factors);
    factorize_into(b, factors);
}

// --- BigInt Support ---

pub fn is_prime_big(n: &BigInt) -> bool {
    if let Some(u) = n.to_u64() {
        return is_prime(u);
    }
    if n < &BigInt::from(2u32) {
        return false;
    }
    if n.is_even() {
        return n == &BigInt::from(2u32);
    }

    // Miller-Rabin for BigInt (probabilistic)
    let mut d = n - 1u32;
    let mut s = 0u32;
    while d.is_even() {
        d >>= 1;
        s += 1;
    }
    let bases = [2u32, 3, 5, 7, 11, 13, 17, 19, 23];
    'outer: for &a in &bases {
        let a_bi = BigInt::from(a);
        let mut x = a_bi.modpow(&d, n);
        if x.is_one() || x == n - 1u32 {
            continue;
        }
        for _ in 1..s {
            x = (&x * &x) % n;
            if x == n - 1u32 {
                continue 'outer;
            }
        }
        return false;
    }
    true
}

pub fn factorize_big(n: &BigInt) -> BTreeMap<BigInt, u32> {
    let mut factors = BTreeMap::new();
    if n < &BigInt::from(2u32) {
        return factors;
    }
    factorize_into_big(n, &mut factors);
    factors
}

fn factorize_into_big(n: &BigInt, factors: &mut BTreeMap<BigInt, u32>) {
    if n.is_one() {
        return;
    }
    if is_prime_big(n) {
        *factors.entry(n.clone()).or_insert(0) += 1;
        return;
    }
    // Try Pollard's rho first
    if let Some(d) = pollards_rho_big(n, 2000) {
        factorize_into_big(&d, factors);
        factorize_into_big(&(n / &d), factors);
        return;
    }
    // If n is large and Pollard fails, use Quadratic Sieve
    if n.bits() > 40 {
        if let Some(d) = quadratic_sieve(n) {
            factorize_into_big(&d, factors);
            factorize_into_big(&(n / &d), factors);
            return;
        }
    }
    // Fallback to naive or trial division for remaining (should not reach here for most cases)
    let mut rem = n.clone();
    let mut d = BigInt::from(2u32);
    while &d * &d <= rem {
        while (&rem % &d).is_zero() {
            *factors.entry(d.clone()).or_insert(0) += 1;
            rem /= &d;
        }
        d += 1u32;
    }
    if rem > BigInt::one() {
        *factors.entry(rem).or_insert(0) += 1;
    }
}

fn pollards_rho_big(n: &BigInt, max_iters: usize) -> Option<BigInt> {
    if n.is_even() {
        return Some(BigInt::from(2u32));
    }
    let mut rng = thread_rng();
    let one = BigInt::one();
    let f = |x: &BigInt, c: &BigInt, m: &BigInt| -> BigInt { (x * x + c) % m };
    for _ in 0..3 {
        let c = BigInt::from(rng.gen_range(1u64..=1_000_000u64));
        let mut x = BigInt::from(rng.gen_range(2u64..=1_000_000u64)) % n;
        let mut y = x.clone();
        let mut d = one.clone();
        for _ in 0..max_iters {
            x = f(&x, &c, n);
            y = f(&f(&y, &c, n), &c, n);
            d = (&x - &y).abs().gcd(n);
            if d > one {
                break;
            }
        }
        if d > one && &d < n {
            return Some(d);
        }
    }
    None
}

// --- Quadratic Sieve ---

mod sieve;
pub use sieve::*;
