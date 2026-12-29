use super::syntax::{is_valid_identifier, parse_expression, Expression};
use std::collections::HashMap;

pub type Function<'a, T> = Box<dyn Fn(&[T]) -> Result<T, String> + 'a>;

/// Domains supply literals, operators, variables and named functions.
pub struct Evaluator<'a, T> {
    pub literal: fn(&str) -> Result<T, String>,
    pub binary: fn(char, T, T) -> Result<T, String>,
    pub variables: HashMap<String, T>,
    pub functions: HashMap<String, Function<'a, T>>,
}

impl<T: Clone> Evaluator<'_, T> {
    pub fn evaluate(&self, input: &str) -> Result<T, String> {
        self.evaluate_ast(&parse_expression(input)?)
    }

    pub fn evaluate_ast(&self, expression: &Expression) -> Result<T, String> {
        if let Some(name) = self
            .variables
            .keys()
            .chain(self.functions.keys())
            .find(|n| !is_valid_identifier(n))
        {
            return Err(format!("Invalid name {name}"));
        }
        self.eval(expression)
    }

    fn eval(&self, expr: &Expression) -> Result<T, String> {
        use Expression::*;
        let variable = |name: &str| {
            self.variables
                .get(name)
                .cloned()
                .ok_or_else(|| format!("Unknown variable {name}"))
        };
        match expr {
            Number(s) => (self.literal)(s),
            Identifier(name) => variable(name),
            Negative(arg) => (self.binary)('*', (self.literal)("-1")?, self.eval(arg)?),
            Binary(op, a, b) => (self.binary)(*op, self.eval(a)?, self.eval(b)?),
            Apply(name, args) => {
                if let Some(f) = self.functions.get(name) {
                    let values = args
                        .iter()
                        .map(|a| self.eval(a))
                        .collect::<Result<Vec<_>, _>>()?;
                    f(&values)
                } else if let [arg] = args.as_slice() {
                    (self.binary)('*', variable(name)?, self.eval(arg)?)
                } else {
                    Err(format!("Unknown function {name}"))
                }
            }
        }
    }
}

pub fn scalar_evaluator<'a>() -> Evaluator<'a, f64> {
    Evaluator {
        variables: HashMap::new(),
        functions: HashMap::new(),
        literal: |s| s.parse().map_err(|_| format!("Invalid number {s}")),
        binary: |op, a, b| {
            let result = match op {
                '+' => a + b,
                '-' => a - b,
                '*' => a * b,
                '/' => a / b,
                '^' => a.powf(b),
                _ => return Err("Unknown operator".into()),
            };
            if result.is_finite() {
                Ok(result)
            } else {
                Err("Non-finite result".into())
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn binding_and_precedence() {
        let mut e = scalar_evaluator();
        e.variables
            .extend([("A".into(), 2.), ("B".into(), 3.), ("AB".into(), 8.)]);
        assert_eq!(e.evaluate("AB-A*B"), Ok(2.));
        assert_eq!(e.evaluate("A(B+1)"), Ok(8.));
        assert_eq!(e.evaluate("-A^2 + A^-1"), Ok(-3.5));
        assert_eq!(e.evaluate("2^3^2"), Ok(512.));
        e.functions
            .insert("A".into(), Box::new(|args| Ok(args.iter().sum())));
        assert_eq!(e.evaluate("A(2, B)"), Ok(5.));
        for bad in ["2A", "(A+B)A", "A(", "A(1,)", "A/0", "1e+"] {
            assert!(e.evaluate(bad).is_err())
        }
        assert!(!is_valid_identifier("foo("));
    }
}

impl<T: Clone> Evaluator<'_, T> {
    pub fn define(
        &mut self,
        lines: &str,
        parse: impl Fn(&str) -> Result<T, String>,
    ) -> Result<(), String> {
        for line in lines.lines().map(str::trim).filter(|l| !l.is_empty()) {
            let (name, raw) = line.split_once('=').ok_or("Expected name=value")?;
            let name = name.trim();
            if !is_valid_identifier(name) || self.variables.contains_key(name) {
                return Err(format!("Invalid or duplicate name {name}"));
            }
            self.variables.insert(name.into(), parse(raw.trim())?);
        }
        Ok(())
    }
}

pub fn finite(s: &str) -> Result<f64, String> {
    s.trim()
        .parse::<f64>()
        .ok()
        .filter(|x| x.is_finite())
        .ok_or_else(|| format!("Invalid number {s}"))
}

pub fn coefficients(s: &str) -> Result<Vec<f64>, String> {
    s.split(',').map(finite).collect()
}
