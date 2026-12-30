use super::*;

impl fmt::Display for Rational {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.numer == 0 {
            return write!(f, "0");
        }
        // 表示前にコピーして正規化 (性能重視なら optional 化可能)
        let mut tmp = *self;
        tmp.normalize();
        if tmp.denom == 1 {
            return write!(f, "{}", tmp.numer);
        }
        write!(f, "{}/{}", tmp.numer, tmp.denom)
    }
}

impl FromStr for Rational {
    type Err = AlgebraicError;
    fn from_str(s: &str) -> Result<Self> {
        fn strip_wrapping_parens(mut s: &str) -> &str {
            loop {
                let t = s.trim();
                if t.len() >= 2 && t.starts_with('(') && t.ends_with(')') {
                    s = &t[1..t.len() - 1];
                    continue;
                }
                return t;
            }
        }

        let parts: Vec<&str> = s.split('/').collect();
        if parts.len() == 1 {
            let p0 = strip_wrapping_parens(parts[0]);
            let p0_clean: String = p0.chars().filter(|c| !c.is_whitespace()).collect();
            let n: i64 = p0_clean.parse().map_err(|_| {
                AlgebraicError::ParseError(format!("Invalid integer: {}", parts[0]))
            })?;
            Ok(Rational::from_int(n))
        } else if parts.len() == 2 {
            let p0 = strip_wrapping_parens(parts[0]);
            let p1 = strip_wrapping_parens(parts[1]);
            let p0_clean: String = p0.chars().filter(|c| !c.is_whitespace()).collect();
            let p1_clean: String = p1.chars().filter(|c| !c.is_whitespace()).collect();
            let n: i64 = p0_clean.parse().map_err(|_| {
                AlgebraicError::ParseError(format!("Invalid numerator: {}", parts[0]))
            })?;
            let d: i64 = p1_clean.parse().map_err(|_| {
                AlgebraicError::ParseError(format!("Invalid denominator: {}", parts[1]))
            })?;
            Rational::try_new(n, d)
        } else {
            Err(AlgebraicError::ParseError(format!(
                "Invalid rational format: {}",
                s
            )))
        }
    }
}
