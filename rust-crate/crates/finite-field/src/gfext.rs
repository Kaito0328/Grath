use crate::gfp::GFp; // for convenience helpers; generic impl works for any Field
use linalg::Field;
use num_traits::{One, Zero};
use polynomial::core::Polynomial;
use std::fmt::{Debug, Display, Formatter};
use std::iter::Sum;
use std::ops::{Add, Div, Mul, Neg, Sub};
use std::sync::Arc;

// Polynomial に委譲した拡張ユークリッド互除法
fn poly_ext_gcd_poly<F: Field>(
    mut a: Polynomial<F>,
    mut b: Polynomial<F>,
) -> (Polynomial<F>, Polynomial<F>, Polynomial<F>) {
    // 返り値: (s, t, g) で s*a0 + t*b0 = g = gcd(a0, b0)
    let mut s0 = Polynomial::one();
    let mut t0 = Polynomial::zero();
    let mut s1 = Polynomial::zero();
    let mut t1 = Polynomial::one();

    while !b.is_zero() {
        let (q, r) = a.div_rem(&b);
        let ns = &s0 - &(&q * &s1);
        let nt = &t0 - &(&q * &t1);
        a = b;
        b = r;
        s0 = s1;
        t0 = t1;
        s1 = ns;
        t1 = nt;
    }
    (s0, t0, a) // a が gcd
}

// 拡大体: 既約多項式 px を法とする多項式係数ベクトル
#[derive(Clone)]
pub struct GFExt<F: Field + Clone + PartialEq> {
    px: Arc<Vec<F>>, // 既約多項式
    coeffs: Vec<F>,  // 低次→高次
}

impl<F: Field + Clone + PartialEq + Zero> GFExt<F> {
    pub fn new(px: Arc<Vec<F>>, coeffs: Vec<F>) -> Self {
        Self {
            px: px.clone(),
            coeffs: Self::mod_poly(&px, coeffs),
        }
    }
    fn mod_poly(px: &Arc<Vec<F>>, v: Vec<F>) -> Vec<F> {
        let r = Polynomial::new(v)
            .div_rem(&Polynomial::new((**px).clone()))
            .1;
        r.coeffs
    }
    pub fn from_base(px: Arc<Vec<F>>, a: F) -> Self {
        Self::new(px, vec![a])
    }
    pub fn is_zero(&self) -> bool {
        self.coeffs.len() == 1 && self.coeffs[0].is_zero()
    }
    pub fn is_one(&self) -> bool {
        self.coeffs.len() == 1 && self.coeffs[0] == F::one()
    }
    pub fn px(&self) -> Arc<Vec<F>> {
        self.px.clone()
    }
    pub fn coeffs(&self) -> &[F] {
        &self.coeffs
    }

    pub fn inv(&self) -> crate::prelude::FieldResult<Self> {
        if self.is_zero() {
            return Err(crate::error::FieldError::DivisionByZero);
        }
        let px_poly = Polynomial::new((*(self.px)).clone());
        let val_poly = Polynomial::new(self.coeffs.clone());
        let (_s, t, g) = poly_ext_gcd_poly(px_poly, val_poly);
        if g.deg() == 0 {
            let c = g.get(0);
            let cinv = F::one() / c;
            let tnorm = &t * cinv;
            Ok(GFExt::new(self.px.clone(), tnorm.coeffs))
        } else {
            Err(crate::error::FieldError::InvalidModulus {
                text: "gcd is not constant; modulus may not be irreducible".to_string(),
            })
        }
    }

    pub fn try_inv(&self) -> crate::prelude::FieldResult<Self> {
        self.inv()
    }
}

impl<F: Field + Clone + PartialEq + Zero> PartialEq for GFExt<F> {
    fn eq(&self, other: &Self) -> bool {
        // ゼロ要素は px に依らず同一とみなす
        if self.is_zero() && other.is_zero() {
            return true;
        }
        // それ以外は係数が一致かつ px も同一（内容一致）
        self.coeffs == other.coeffs && *self.px == *other.px
    }
}
impl<F: Field + Clone + PartialEq + Zero> Eq for GFExt<F> {}

// 補助: GF(2^m) 用（u8 との相互変換, AES 多項式など）
impl GFExt<GFp<2>> {
    pub fn from_u8(px: Arc<Vec<GFp<2>>>, x: u8) -> Self {
        let mut coeffs = Vec::new();
        for i in 0..8 {
            if ((x >> i) & 1) == 1 {
                coeffs.resize(i + 1, GFp::<2>(0));
                coeffs[i] = GFp::<2>(1);
            }
        }
        if coeffs.is_empty() {
            coeffs.push(GFp::<2>(0));
        }
        GFExt::new(px, coeffs)
    }
    pub fn to_u8(&self) -> u8 {
        let mut v = 0u8;
        for (i, c) in self.coeffs.iter().enumerate() {
            if i < 8 && c.0 == 1 {
                v |= 1 << i;
            }
        }
        v
    }
}

mod display;
pub use display::*;
mod operators;
