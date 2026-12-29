//! Infix syntax for domain-specific expressions. Keep decimal literals exact until evaluation.
#[derive(Clone, Debug, PartialEq)]
pub enum Expression {
    Number(String),
    Identifier(String),
    Negative(Box<Self>),
    Binary(char, Box<Self>, Box<Self>),
    Apply(String, Vec<Self>),
}

pub fn is_valid_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_alphabetic() || c == '_')
        && chars.all(|c| c.is_alphanumeric() || c == '_')
}

struct Reader<'a> {
    rest: &'a str,
    budget: usize,
}
impl Reader<'_> {
    fn peek(&mut self) -> Option<char> {
        self.rest = self.rest.trim_start();
        self.rest.chars().next()
    }
    fn take(&mut self, c: char) -> bool {
        if self.peek() != Some(c) {
            return false;
        }
        self.rest = &self.rest[c.len_utf8()..];
        true
    }
    fn expression(&mut self, min: u8) -> Result<Expression, String> {
        use Expression::*;
        if self.budget == 0 {
            return Err("Expression too complex".into());
        }
        self.budget -= 1;
        let first = self.peek().ok_or("Expected operand")?;
        let mut lhs = match first {
            '+' | '-' => {
                self.take(first);
                let arg = self.expression(3)?;
                if first == '-' {
                    Negative(Box::new(arg))
                } else {
                    arg
                }
            }
            '(' => {
                self.take('(');
                let value = self.expression(0)?;
                if !self.take(')') {
                    return Err("Expected ')'".into());
                }
                value
            }
            '0'..='9' | '.' => {
                let original = self.rest;
                self.rest = self.rest.trim_start_matches(|c: char| c.is_ascii_digit());
                if let Some(part) = self.rest.strip_prefix('.') {
                    self.rest = part.trim_start_matches(|c: char| c.is_ascii_digit());
                }
                if self.rest.starts_with(['e', 'E']) {
                    self.rest = &self.rest[1..];
                    if self.rest.starts_with(['+', '-']) {
                        self.rest = &self.rest[1..];
                    }
                    self.rest = self.rest.trim_start_matches(|c: char| c.is_ascii_digit());
                }
                let literal = &original[..original.len() - self.rest.len()];
                if !literal.parse::<f64>().is_ok_and(f64::is_finite) {
                    return Err(format!("Invalid number {literal}"));
                }
                Number(literal.into())
            }
            c if c.is_alphabetic() || c == '_' => {
                let original = self.rest;
                self.rest = self
                    .rest
                    .trim_start_matches(|ch: char| ch.is_alphanumeric() || ch == '_');
                let name = original[..original.len() - self.rest.len()].to_owned();
                if self.take('(') {
                    let mut args = Vec::new();
                    if !self.take(')') {
                        loop {
                            args.push(self.expression(0)?);
                            if self.take(')') {
                                break;
                            }
                            if !self.take(',') {
                                return Err("Expected ',' or ')'".into());
                            }
                        }
                    }
                    Apply(name, args)
                } else {
                    Identifier(name)
                }
            }
            _ => return Err(format!("Unexpected character {first}")),
        };
        while let Some(op) = self.peek() {
            let prec = match op {
                '+' | '-' => 1,
                '*' | '/' => 2,
                '^' => 4,
                _ => break,
            };
            if prec < min {
                break;
            }
            self.take(op);
            let rhs = self.expression(prec + u8::from(op != '^'))?;
            lhs = Binary(op, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }
}

pub fn parse_expression(input: &str) -> Result<Expression, String> {
    if input.len() > 8192 {
        return Err("Expression too long".into());
    }
    let mut reader = Reader {
        rest: input,
        budget: 128,
    };
    let value = reader.expression(0)?;
    if let Some(c) = reader.peek() {
        return Err(format!("Unexpected '{c}', use * for multiplication"));
    }
    Ok(value)
}
