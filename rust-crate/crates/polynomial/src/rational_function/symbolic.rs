use crate::core::Polynomial;
use crate::rational_function::core::RationalFunction;
use algebraic::{complex::SymbolicComplex as C, expr::SymbolicExpr as E, rational::Rational as R};
use num_traits::Zero;

impl RationalFunction<R> {
    /// 象徴式での評価（x に SymbolicExpr を代入）
    pub fn eval_expr(&self, x: E) -> E {
        let num = self.numerator.eval_expr(x.clone());
        let den = self.denominator.eval_expr(x);
        (num / den).simplify()
    }
}

impl RationalFunction<E> {
    pub fn eval_expr(&self, x: E) -> E {
        let num = self.numerator.eval_expr(x.clone());
        let den = self.denominator.eval_expr(x);
        (num / den).simplify()
    }
}

// ---- Public: symbolic zeros/poles (complex) ----
impl RationalFunction<R> {
    pub fn zeros_symbolic(&self) -> Vec<C> {
        self.numerator.find_roots_symbolic()
    }
    pub fn poles_symbolic(&self) -> Vec<C> {
        self.denominator.find_roots_symbolic()
    }
}

// ---- Partial fraction expansion in SymbolicExpr (only when all poles are rational and linear) ----
impl RationalFunction<R> {
    /// 部分分数の SymbolicExpr 形式を返す（変数は "x"）。
    /// サポート範囲:
    /// - 一次因子 (x - r)^m（r は有理数）
    /// - 実係数の二次既約因子 Q(x) の冪 Q(x)^m が高々1種類だけ含まれる場合
    ///   （例: (x^2 + x + 1)^2 や (x^2+1) など。一次因子との混在可）。
    /// 上記以外（異なる二次因子が複数存在など）は None を返す。
    pub fn partial_fraction_symbolic_expr(&self) -> Option<E> {
        // 1) 多項式部分と真分数部に分解
        let mut num = self.numerator.clone();
        let mut poly_part = Polynomial::zero();
        if self.denominator.deg() < self.numerator.deg() {
            (num, poly_part) = num.div_rem(&self.denominator);
        }

        // 2) 一次因子と（あれば）複数の二次因子 Q_i^m_i を抽出（線形方程式アプローチを優先）
        let (linear_factors, mut leftover) = factor_over_rationals(self.denominator.clone());
        let mut quads: Vec<(Polynomial<R>, usize)> = Vec::new();
        // 2a) 特に (x^4 + a x^2 + b) 形を優先検出（x^2 + c1)(x^2 + c2)）
        if let Some(mut qs) = detect_quadratics_even_quartic(&leftover) {
            // 検証: これらの積で leftover を割り切れるか
            let mut prod = Polynomial::one();
            for (q, _) in qs.iter() {
                prod = &prod * q;
            }
            let (qdiv, rmd) = leftover.div_rem(&prod);
            if rmd.is_zero() {
                quads.append(&mut qs);
                leftover = qdiv; // 通常は定数1
            }
        }
        // 繰り返し gcd で二次因子を取り出す（異なる二次因子を順次検出）
        if leftover.deg() >= 2 {
            loop {
                match detect_single_quadratic_chain(&leftover)? {
                    Some((q, m)) => {
                        let q_pow = pow_poly(&q, m);
                        let (qdiv, rmd) = leftover.div_rem(&q_pow);
                        if !rmd.is_zero() {
                            return None;
                        }
                        quads.push((q, m));
                        leftover = qdiv;
                        if leftover.deg() <= 0 {
                            break;
                        }
                    }
                    None => break,
                }
            }
        }
        if quads.len() > 0 {
            if leftover.deg() >= 1 {
                return None;
            }
            // 単一の二次因子鎖のみなら、根ベース（繰り返し二次対応）でまず試す
            if quads.len() == 1 {
                if let Some(expr) = pfe_via_repeated_quadratic_root_based(
                    &num,
                    &self.denominator,
                    &poly_part,
                    &linear_factors,
                    &quads[0],
                ) {
                    return Some(expr);
                }
            }
            // フォールバック: 一般の線形方程式アプローチ
            let expr = pfe_via_linear_system(
                &num,
                &self.denominator,
                &poly_part,
                &linear_factors,
                &quads,
            )?;
            return Some(expr);
        }

        // 3) 二次因子が見つからなかった場合のみ、4次以下の単純根で残差法を適用
        if self.denominator.deg() >= 1 && self.denominator.deg() <= 4 {
            let deriv = differentiate_poly(&self.denominator);
            let g = Polynomial::gcd(&self.denominator, &deriv);
            if g.deg() == 0 {
                if let Some(expr) = pfe_via_simple_residues(&num, &self.denominator, &poly_part) {
                    return Some(expr);
                }
            } else {
                // 重根だが二次因子が無い（=全て有理一次因子の重複）ケースは、高次残差で処理
                let (linear_factors, leftover) = factor_over_rationals(self.denominator.clone());
                if leftover.deg() <= 0 {
                    if let Some(expr) = pfe_via_linear_residues_with_repeats(
                        &num,
                        &self.denominator,
                        &poly_part,
                        &linear_factors,
                    ) {
                        return Some(expr);
                    }
                }
            }
        }

        None
    }
}

fn differentiate_poly(p: &Polynomial<R>) -> Polynomial<R> {
    let deg = p.deg();
    if deg <= 0 {
        return Polynomial::zero();
    }
    let mut new_coeffs: Vec<R> = Vec::with_capacity(deg as usize);
    for (i, coeff) in p.coeffs.iter().enumerate().skip(1) {
        let k = R::from_int(i as i64);
        new_coeffs.push(coeff.clone() * k);
    }
    Polynomial::new(new_coeffs)
}

// ---- Complex evaluation helpers (for 4次以下・単純根の残差法) ----
fn eval_poly_at_complex(p: &Polynomial<R>, z: &C) -> C {
    // Horner 法: acc = 0; for k from deg..0: acc = acc*z + c_k
    let mut acc = C::zero();
    for coeff in p.coeffs.iter().rev() {
        acc = acc.mul(z);
        let c = E::rational(coeff.numer(), coeff.denom() as i64);
        acc = acc.add(&C::from_real(c));
    }
    acc
}

fn conj(c: &C) -> C {
    C {
        re: c.re.clone(),
        im: (-c.im.clone()).simplify(),
    }
}

// ---- Residue-based PFE for repeated rational linear roots (no quadratic factors) ----
fn pfe_via_linear_residues_with_repeats(
    num: &Polynomial<R>,
    den: &Polynomial<R>,
    poly_part: &Polynomial<R>,
    linear_factors: &Vec<(R, usize)>,
) -> Option<E> {
    if den.deg() <= 0 {
        return Some(poly_part.eval_expr(E::Symbol("x".into())));
    }
    // verify no non-linear leftover: enforced by caller
    let x = E::Symbol("x".into());
    let mut terms: Vec<E> = vec![poly_part.eval_expr(x.clone())];
    for (r, m) in linear_factors.iter() {
        // G(x) = D(x)/(x-r)^m
        let lin = Polynomial::new(vec![-r.clone(), R::from_int(1)]);
        let linp = pow_poly(&lin, *m);
        let g = poly_div_exact(den, &linp)?;
        // h(x) = N(x)/G(x)
        let h_num = num.clone();
        let h_den = g.clone();
        // Prepare factorials as rationals
        for j in 1..=*m {
            // order k = m-j derivative of h evaluated at r
            let k = (*m - j) as usize;
            let mut cur_num = h_num.clone();
            let mut cur_den = h_den.clone();
            // take k derivatives of cur_num/cur_den
            for _ in 0..k {
                let n_prime = differentiate_poly(&cur_num);
                let d_prime = differentiate_poly(&cur_den);
                // (N' D - N D') / D^2
                let top = &(&n_prime * &cur_den) - &(&cur_num * &d_prime);
                let bot = &cur_den * &cur_den;
                cur_num = top;
                cur_den = bot;
            }
            // evaluate at r
            let nr = cur_num.eval(r.clone());
            let dr = cur_den.eval(r.clone());
            if dr.is_zero() {
                return None;
            } // should not happen (analytic at r)
            let mut a_j = nr / dr; // Rational
                                   // divide by (m-j)! factor
            let fact = factorial((m - j) as u32);
            a_j = a_j / R::from_int(fact as i64);
            // term A_j / (x - r)^j
            if !a_j.is_zero() {
                let base = (x.clone() + E::Rational((-r.clone()).simplified())).simplify();
                let term =
                    (E::Rational(a_j.simplified()) * E::pow(base, E::int(-(j as i64)))).simplify();
                terms.push(term);
            }
        }
    }
    Some(E::add(terms).simplify())
}

fn factorial(n: u32) -> u64 {
    (1..=n as u64).product::<u64>()
}

// ---- Linear system construction and solve for PFE ----
fn pow_poly(p: &Polynomial<R>, n: usize) -> Polynomial<R> {
    if n == 0 {
        return Polynomial::one();
    }
    let mut acc = Polynomial::one();
    for _ in 0..n {
        acc = &acc * p;
    }
    acc
}

fn poly_div_exact(p: &Polynomial<R>, d: &Polynomial<R>) -> Option<Polynomial<R>> {
    let (q, r) = p.div_rem(d);
    if r.is_zero() {
        Some(q)
    } else {
        None
    }
}

mod factorization;
use factorization::*;
mod residues;
use residues::*;
mod repeated_quadratic;
use repeated_quadratic::*;
mod quadratic_factors;
use quadratic_factors::*;
mod linear_system;
use linear_system::*;
