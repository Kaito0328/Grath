use super::*;

// Operators
impl<F: Ring> Add for &Polynomial<F> {
    type Output = Polynomial<F>;
    fn add(self, other: Self) -> Self::Output {
        let n = self.coeffs.len().max(other.coeffs.len());
        let mut v = vec![F::zero(); n];
        for (i, coeff) in v.iter_mut().enumerate() {
            *coeff = self.get(i) + other.get(i);
        }
        Polynomial::new(v)
    }
}

impl<F: Ring> Sub for &Polynomial<F> {
    type Output = Polynomial<F>;
    fn sub(self, other: Self) -> Self::Output {
        let n = self.coeffs.len().max(other.coeffs.len());
        let mut v = vec![F::zero(); n];
        for (i, coeff) in v.iter_mut().enumerate() {
            *coeff = self.get(i) - other.get(i);
        }
        Polynomial::new(v)
    }
}

impl<F: Ring> Mul for &Polynomial<F> {
    type Output = Polynomial<F>;
    fn mul(self, other: Self) -> Self::Output {
        if self.deg() < 0 || other.deg() < 0 {
            return Polynomial::zero();
        }
        let mut v = vec![F::zero(); self.coeffs.len() + other.coeffs.len() - 1];
        for i in 0..self.coeffs.len() {
            for j in 0..other.coeffs.len() {
                v[i + j] = v[i + j].clone() + self.coeffs[i].clone() * other.coeffs[j].clone();
            }
        }
        Polynomial::new(v)
    }
}

impl<F: Field> Div for &Polynomial<F> {
    type Output = Polynomial<F>;
    fn div(self, rhs: Self) -> Self::Output {
        let (q, _r) = self.div_rem(rhs);
        q
    }
}

// Provide owned versions
impl<F: Ring> Add for Polynomial<F> {
    type Output = Polynomial<F>;
    fn add(self, rhs: Self) -> Self::Output {
        &self + &rhs
    }
}
impl<F: Ring> Sub for Polynomial<F> {
    type Output = Polynomial<F>;
    fn sub(self, rhs: Self) -> Self::Output {
        &self - &rhs
    }
}
impl<F: Ring> Mul for Polynomial<F> {
    type Output = Polynomial<F>;
    fn mul(self, rhs: Self) -> Self::Output {
        &self * &rhs
    }
}
impl<F: Field> Div for Polynomial<F> {
    type Output = Polynomial<F>;
    fn div(self, rhs: Self) -> Self::Output {
        &self / &rhs
    }
}

// Scalar Operators
impl<F: Ring> Mul<F> for &Polynomial<F> {
    type Output = Polynomial<F>;
    fn mul(self, rhs: F) -> Self::Output {
        Polynomial::new(
            self.coeffs
                .iter()
                .map(|c| c.clone() * rhs.clone())
                .collect(),
        )
    }
}

impl<F: Ring> Mul<F> for Polynomial<F> {
    type Output = Polynomial<F>;
    fn mul(self, rhs: F) -> Self::Output {
        &self * rhs
    }
}

impl<F: Field> Div<F> for &Polynomial<F> {
    type Output = Polynomial<F>;
    fn div(self, rhs: F) -> Self::Output {
        let inv = F::one() / rhs;
        self * inv
    }
}

impl<F: Field> Div<F> for Polynomial<F> {
    type Output = Polynomial<F>;
    fn div(self, rhs: F) -> Self::Output {
        &self / rhs
    }
}
