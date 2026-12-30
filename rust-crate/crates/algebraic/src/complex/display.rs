use super::*;

impl fmt::Display for SymbolicComplex {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // both parts simplified for display
        let re = self.re.clone().simplify();
        let im = self.im.clone().simplify();
        // Cases
        // If imaginary zero -> display real only
        if let SymbolicExpr::Rational(r) = &im {
            if r.is_zero() {
                return write!(f, "{}", re);
            }
        }
        // If real zero -> just imag part
        if let SymbolicExpr::Rational(rre) = &re {
            if rre.is_zero() {
                return write_imag_part(f, &im);
            }
        }
        // General form a ± b i (imag part rational) or a + (expr)i
        write!(f, "{}", re)?;
        match &im {
            SymbolicExpr::Rational(r) => {
                let n = r.numer();
                if n < 0 {
                    let abs = crate::rational::Rational::new(-n, r.denom() as i64);
                    if abs.is_one() {
                        write!(f, " - i")
                    } else {
                        write!(f, " - {}i", abs)
                    }
                } else if r.is_one() {
                    write!(f, " + i")
                } else {
                    write!(f, " + {}i", r)
                }
            }
            other => write!(f, " + ({} )i", other),
        }
    }
}

// Helper to format pure imaginary when real part is zero
fn write_imag_part(f: &mut fmt::Formatter<'_>, im: &SymbolicExpr) -> fmt::Result {
    match im {
        SymbolicExpr::Rational(r) => {
            if r.is_one() {
                write!(f, "i")
            } else if r.is_minus_one() {
                write!(f, "-i")
            } else {
                write!(f, "{}i", r)
            }
        }
        other => write!(f, "({})i", other),
    }
}

// Temporary trait-like helper to extract Rational from SymbolicExpr when known
// (Removed temp AsRationalOpt helper after refactor)
