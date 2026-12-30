use super::rational::Rational;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use std::str::FromStr;

use crate::error::Result;

mod eval;
mod syntax;
pub use eval::{coefficients, finite, scalar_evaluator, Evaluator, Function};
pub use syntax::{is_valid_identifier, parse_expression, Expression};
pub mod fmt;
pub mod ops;
pub(crate) mod parser;
mod rules;
mod tests;

use parser::Parser;

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SymbolicExpr {
    Rational(Rational),

    // π や e のようなシンボル (今回は不要かもしれませんが、拡張性のため)
    Symbol(String),

    // 和: a + b + c ...
    // Add(vec![expr1, expr2]) のように複数の項をVecで持つと、
    // a + b と b + a の区別をなくせるなど、正規化しやすくなります。
    Add(Vec<SymbolicExpr>),

    // 積: a * b * c ...
    // こちらもVecで持ちます。
    Mul(Vec<SymbolicExpr>),

    // べき乗: base^exponent
    // これで平方根 (x^(1/2)) や逆数 (x^(-1)) も統一的に表現できます。
    Pow(Box<SymbolicExpr>, Box<SymbolicExpr>),
}

impl Default for SymbolicExpr {
    fn default() -> Self {
        SymbolicExpr::Rational(Rational::default())
    }
}

impl FromStr for SymbolicExpr {
    type Err = crate::error::AlgebraicError;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        Parser::new(s)?.parse()
    }
}

impl SymbolicExpr {
    pub fn from_latex(latex: &str) -> Result<Self> {
        let text = crate::latex::latex_to_infix(latex);
        text.parse::<SymbolicExpr>()
    }

    pub fn rational(n: i64, d: i64) -> Self {
        SymbolicExpr::Rational(Rational::new(n, d))
    }
    pub fn int(n: i64) -> Self {
        SymbolicExpr::Rational(Rational::from(n))
    }

    pub fn expand(self) -> SymbolicExpr {
        match self {
            SymbolicExpr::Add(v) => {
                let inner: Vec<_> = v.into_iter().map(|e| e.expand()).collect();
                SymbolicExpr::add(inner)
            }
            SymbolicExpr::Mul(factors) => {
                let current_factors = factors.into_iter().map(|f| f.expand()).collect::<Vec<_>>();

                // Distribute: (a+b)*(c+d) -> ac+ad+bc+bd
                // We do it pairwise
                let mut result = SymbolicExpr::int(1);
                for f in current_factors {
                    result = match (result, f) {
                        (SymbolicExpr::Add(terms_a), SymbolicExpr::Add(terms_b)) => {
                            let mut new_terms = Vec::new();
                            for ta in terms_a {
                                for tb in &terms_b {
                                    new_terms.push(SymbolicExpr::mul(vec![ta.clone(), tb.clone()]));
                                }
                            }
                            SymbolicExpr::add(new_terms)
                        }
                        (SymbolicExpr::Add(terms), other) | (other, SymbolicExpr::Add(terms)) => {
                            let mut new_terms = Vec::new();
                            for t in terms {
                                new_terms.push(SymbolicExpr::mul(vec![t, other.clone()]));
                            }
                            SymbolicExpr::add(new_terms)
                        }
                        (a, b) => SymbolicExpr::mul(vec![a, b]),
                    };
                }
                result
            }
            SymbolicExpr::Pow(b, e) => {
                let bb = b.expand();
                let ee = e.expand();
                // We only expand small integer powers for now to avoid explosion
                if let SymbolicExpr::Rational(r) = &ee {
                    if r.denom() == 1 && r.numer() >= 2 && r.numer() <= 4 {
                        let mut res = bb.clone();
                        for _ in 1..r.numer() {
                            res = SymbolicExpr::mul(vec![res, bb.clone()]).expand();
                        }
                        return res;
                    }
                }
                SymbolicExpr::pow(bb, ee)
            }
            leaf => leaf,
        }
    }

    pub fn simplify(self) -> SymbolicExpr {
        match self {
            SymbolicExpr::Add(v) => {
                let inner: Vec<_> = v.into_iter().map(|e| e.simplify()).collect();
                SymbolicExpr::add(inner)
            }
            SymbolicExpr::Mul(v) => {
                let inner: Vec<_> = v.into_iter().map(|e| e.simplify()).collect();
                let flattened_pows = rules::distribute_pow_over_mul(inner);
                let merged_pows = rules::merge_same_exponent_pows(flattened_pows);
                let merged_bases = rules::merge_same_base_pows(merged_pows);
                let distributed = rules::distribute_constant_into_add(merged_bases);
                let simplified_mul = rules::absorb_coefficients_into_powers(distributed);
                let combined = rules::combine_identical_factors_to_pow(simplified_mul);
                SymbolicExpr::mul(combined)
            }
            SymbolicExpr::Pow(b, e) => {
                let bb = b.simplify();
                let ee = e.simplify();
                SymbolicExpr::pow(bb, ee)
            }
            leaf => leaf,
        }
    }

    pub fn substitute(self, sym: &str, val: &SymbolicExpr) -> SymbolicExpr {
        match self {
            SymbolicExpr::Symbol(s) if s == sym => val.clone(),
            SymbolicExpr::Add(terms) => {
                SymbolicExpr::add(terms.into_iter().map(|t| t.substitute(sym, val)).collect())
            }
            SymbolicExpr::Mul(factors) => SymbolicExpr::mul(
                factors
                    .into_iter()
                    .map(|f| f.substitute(sym, val))
                    .collect(),
            ),
            SymbolicExpr::Pow(b, e) => {
                SymbolicExpr::pow(b.substitute(sym, val), e.substitute(sym, val))
            }
            leaf => leaf,
        }
    }
}

mod constructors;
