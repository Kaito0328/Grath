use super::*;

impl<F: Field + Clone + PartialEq + Zero> Add for GFExt<F> {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        if self.is_zero() {
            return GFExt::new(rhs.px.clone(), rhs.coeffs);
        }
        if rhs.is_zero() {
            return GFExt::new(self.px.clone(), self.coeffs);
        }
        let px = if self.px.is_empty() {
            rhs.px.clone()
        } else {
            self.px.clone()
        };
        assert!(
            rhs.px.is_empty() || *px == *rhs.px,
            "GFExt add: px mismatch"
        );
        // Polynomial 加算に委譲
        let s = &Polynomial::new(self.coeffs) + &Polynomial::new(rhs.coeffs);
        GFExt::new(px, s.coeffs)
    }
}
impl<F: Field + Clone + PartialEq + Zero> Sub for GFExt<F> {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        if self.is_zero() {
            let s = &Polynomial::zero() - &Polynomial::new(rhs.coeffs);
            return GFExt::new(rhs.px.clone(), s.coeffs);
        }
        if rhs.is_zero() {
            return GFExt::new(self.px.clone(), self.coeffs);
        }
        let px = if self.px.is_empty() {
            rhs.px.clone()
        } else {
            self.px.clone()
        };
        assert!(
            rhs.px.is_empty() || *px == *rhs.px,
            "GFExt sub: px mismatch"
        );
        let s = &Polynomial::new(self.coeffs) - &Polynomial::new(rhs.coeffs);
        GFExt::new(px, s.coeffs)
    }
}
impl<F: Field + Clone + PartialEq + Zero> Mul for GFExt<F> {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self::Output {
        if self.is_zero() {
            return GFExt::new(rhs.px.clone(), vec![F::zero()]);
        }
        if rhs.is_zero() {
            return GFExt::new(self.px.clone(), vec![F::zero()]);
        }
        if self.is_one() {
            return GFExt::new(rhs.px.clone(), rhs.coeffs);
        }
        if rhs.is_one() {
            return GFExt::new(self.px.clone(), self.coeffs);
        }
        let px = if self.px.is_empty() {
            rhs.px.clone()
        } else {
            self.px.clone()
        };
        assert!(
            rhs.px.is_empty() || *px == *rhs.px,
            "GFExt mul: px mismatch"
        );
        let prod = &Polynomial::new(self.coeffs) * &Polynomial::new(rhs.coeffs);
        // 剰余は new() 側で取られるが、係数が大きいときもあるため一旦生の係数を渡す
        GFExt::new(px, prod.coeffs)
    }
}
impl<F: Field + Clone + PartialEq + Zero> Div for GFExt<F> {
    type Output = Self;
    fn div(self, rhs: Self) -> Self::Output {
        if self.is_zero() {
            return GFExt::new(rhs.px.clone(), vec![F::zero()]);
        }
        if rhs.is_one() {
            return GFExt::new(self.px.clone(), self.coeffs);
        }
        let px = if self.px.is_empty() {
            rhs.px.clone()
        } else {
            self.px.clone()
        };
        assert!(
            rhs.px.is_empty() || *px == *rhs.px,
            "GFExt div: px mismatch"
        );
        let inv = match GFExt::new(px.clone(), rhs.coeffs).inv() {
            Ok(v) => v,
            Err(e) => {
                panic!("GFExt division failed: divisor has no inverse or invalid modulus: {e}")
            }
        };
        GFExt::new(px, self.coeffs) * inv
    }
}

impl<F: Field + Clone + PartialEq + Zero> GFExt<F> {
    pub fn checked_div(self, rhs: Self) -> crate::prelude::FieldResult<Self> {
        if self.is_zero() {
            return Ok(GFExt::new(rhs.px.clone(), vec![F::zero()]));
        }
        if rhs.is_one() {
            return Ok(GFExt::new(self.px.clone(), self.coeffs));
        }
        let px = if self.px.is_empty() {
            rhs.px.clone()
        } else {
            self.px.clone()
        };
        if !(rhs.px.is_empty() || *px == *rhs.px) {
            return Err(crate::error::FieldError::InvalidArgument {
                text: "GFExt div: px mismatch".to_string(),
            });
        }
        let inv = GFExt::new(px.clone(), rhs.coeffs).inv()?;
        Ok(GFExt::new(px, self.coeffs) * inv)
    }
}
impl<F: Field + Clone + PartialEq + Zero> Neg for GFExt<F> {
    type Output = Self;
    fn neg(self) -> Self::Output {
        GFExt::new(
            self.px.clone(),
            self.coeffs.into_iter().map(|c| -c).collect(),
        )
    }
}

impl<F: Field + Clone + PartialEq + Zero> Sum for GFExt<F> {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        // Sum by folding with additive identity
        iter.fold(
            GFExt {
                px: Arc::new(vec![]),
                coeffs: vec![F::zero()],
            },
            |acc, x| acc + x,
        )
    }
}

// 注意: Zero/One は px 無しで返るため、演算側で px を合わせる特別扱いを実装済み
impl<F: Field + Clone + PartialEq + Zero> Zero for GFExt<F> {
    fn zero() -> Self {
        GFExt {
            px: Arc::new(vec![]),
            coeffs: vec![F::zero()],
        }
    }
    fn is_zero(&self) -> bool {
        <GFExt<F>>::is_zero(self)
    }
}
impl<F: Field + Clone + PartialEq + Zero + One> One for GFExt<F> {
    fn one() -> Self {
        GFExt {
            px: Arc::new(vec![]),
            coeffs: vec![F::one()],
        }
    }
}

// linalg トレイト
