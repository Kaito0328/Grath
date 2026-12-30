use crate::core::Polynomial;
use crate::rational_root::find_one_rational_root;
use algebraic::complex::SymbolicComplex;
use algebraic::expr::SymbolicExpr;
use algebraic::rational::Rational;
use num_traits::Zero;

// Helper constructors
fn rat(n: i64, d: i64) -> SymbolicExpr {
    SymbolicExpr::rational(n, d)
}
fn int(n: i64) -> SymbolicExpr {
    SymbolicExpr::int(n)
}
fn add(v: Vec<SymbolicExpr>) -> SymbolicExpr {
    SymbolicExpr::add(v)
}
fn mul(v: Vec<SymbolicExpr>) -> SymbolicExpr {
    SymbolicExpr::mul(v)
}
fn pow(base: SymbolicExpr, exp: SymbolicExpr) -> SymbolicExpr {
    SymbolicExpr::pow(base, exp)
}

fn std_sqrt(expr: SymbolicExpr) -> SymbolicExpr {
    pow(expr, rat(1, 2))
}
fn cbrt(expr: SymbolicExpr) -> SymbolicExpr {
    pow(expr, rat(1, 3))
}
fn neg(e: SymbolicExpr) -> SymbolicExpr {
    mul(vec![int(-1), e])
}
fn sub(a: SymbolicExpr, b: SymbolicExpr) -> SymbolicExpr {
    add(vec![a, neg(b)])
}
fn sdiv(a: SymbolicExpr, b: SymbolicExpr) -> SymbolicExpr {
    mul(vec![a, pow(b, rat(-1, 1))])
}
fn scale(e: SymbolicExpr, n: i64, d: i64) -> SymbolicExpr {
    mul(vec![rat(n, d), e])
}

impl Polynomial<Rational> {
    pub fn symbolic_roots_linear_quadratic(&self) -> Vec<SymbolicComplex> {
        let deg = self.deg();
        if deg < 0 {
            return vec![];
        }
        if deg == 0 {
            return vec![];
        }
        if deg == 1 {
            let c0 = self.coeffs[0];
            let c1 = self.coeffs[1];
            if c1.is_zero() {
                return vec![];
            }
            let root_rat = -c0 / c1;
            let root_expr = SymbolicExpr::rational(root_rat.numer(), root_rat.denom() as i64);
            return vec![SymbolicComplex::from_real(root_expr)];
        }
        if deg == 2 {
            let a0 = self.coeffs[0];
            let a1 = self.coeffs[1];
            let a2 = self.coeffs[2];
            if a2.is_zero() {
                return vec![];
            }
            let four = Rational::from_int(4);
            let two = Rational::from_int(2);
            let d_rat = a1 * a1 - four * a2 * a0;

            fn is_sq(n: i64) -> Option<i64> {
                if n < 0 {
                    None
                } else {
                    let s = (n as f64).sqrt().round() as i64;
                    if s * s == n {
                        Some(s)
                    } else {
                        None
                    }
                }
            }
            fn rational_sqrt(r: &Rational) -> Option<Rational> {
                if r.numer() < 0 {
                    return None;
                }
                if let (Some(sn), Some(sd)) = (is_sq(r.numer()), is_sq(r.denom() as i64)) {
                    Some(Rational::try_new(sn, sd).unwrap())
                } else {
                    None
                }
            }
            if d_rat.numer() < 0 {
                let abs_d = -d_rat;
                let denom = two * a2;
                let re_rat = -a1 / (two * a2);
                let re_expr = SymbolicExpr::rational(re_rat.numer(), re_rat.denom() as i64);
                let sqrt_abs =
                    std_sqrt(SymbolicExpr::rational(abs_d.numer(), abs_d.denom() as i64))
                        .simplify();
                let denom_expr = SymbolicExpr::rational(denom.numer(), denom.denom() as i64);
                let im_expr = sdiv(sqrt_abs, denom_expr).simplify();
                let root_pos = SymbolicComplex {
                    re: re_expr.clone(),
                    im: im_expr.clone(),
                };
                let root_neg = SymbolicComplex {
                    re: re_expr,
                    im: neg(im_expr).simplify(),
                };
                return vec![root_pos, root_neg];
            } else {
                let denom = two * a2;
                let neg_a1 = -a1;
                if let Some(sd) = rational_sqrt(&d_rat) {
                    let r1 = (neg_a1 + sd) / denom;
                    let r2 = (neg_a1 - sd) / denom;
                    let e1 = SymbolicExpr::rational(r1.numer(), r1.denom() as i64);
                    let e2 = SymbolicExpr::rational(r2.numer(), r2.denom() as i64);
                    return vec![
                        SymbolicComplex::from_real(e1),
                        SymbolicComplex::from_real(e2),
                    ];
                }
                let sqrt_d = std_sqrt(SymbolicExpr::rational(d_rat.numer(), d_rat.denom() as i64));
                let denom_expr = SymbolicExpr::rational(denom.numer(), denom.denom() as i64);
                let neg_a1_expr = SymbolicExpr::rational(neg_a1.numer(), neg_a1.denom() as i64);
                let r1 = sdiv(
                    add(vec![neg_a1_expr.clone(), sqrt_d.clone()]),
                    denom_expr.clone(),
                )
                .simplify();
                let r2 = sdiv(add(vec![neg_a1_expr, neg(sqrt_d)]), denom_expr).simplify();
                return vec![
                    SymbolicComplex::from_real(r1),
                    SymbolicComplex::from_real(r2),
                ];
            }
        }
        vec![]
    }

    pub fn find_roots_symbolic(&self) -> Vec<SymbolicComplex> {
        let mut roots: Vec<SymbolicComplex> = Vec::new();
        let mut rem = self.clone();
        loop {
            if rem.deg() <= 0 {
                break;
            }
            if let Some(r) = find_one_rational_root(&rem) {
                let expr = SymbolicExpr::rational(r.numer(), r.denom() as i64);
                roots.push(SymbolicComplex::from_real(expr));
                let factor = Polynomial::new(vec![-r, Rational::from_int(1)]);
                let (q, _) = rem.div_rem(&factor);
                rem = q;
                continue;
            }
            break;
        }
        let rest = match rem.deg() {
            -1 => vec![],
            0 => vec![],
            1 | 2 => rem.symbolic_roots_linear_quadratic(),
            3 => rem.symbolic_roots_cubic(),
            4 => rem.symbolic_roots_quartic(),
            _ => vec![],
        };
        roots.extend(rest);
        roots
    }
}

#[derive(Debug, Clone)]
pub struct PolynomialSolver;

impl std::fmt::Display for PolynomialSolver {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "PolynomialSolver")
    }
}

impl std::str::FromStr for PolynomialSolver {
    type Err = String;
    fn from_str(_s: &str) -> Result<Self, Self::Err> {
        Ok(PolynomialSolver)
    }
}

impl PolynomialSolver {
    pub fn solve_rational(coeffs: Vec<Rational>) -> Vec<SymbolicComplex> {
        let poly = Polynomial::new(coeffs);
        poly.find_roots_symbolic()
    }
}

mod cubic;
mod quartic;
