use super::*;

#[derive(Debug, PartialEq, Clone)]
pub enum Token {
    Number(Rational),
    Plus,
    Minus,
    Star,
    Slash,
    Caret, // ^
    LParen,
    RParen,
    Identifier(String),
    Eof,
}

pub(crate) struct Lexer<'a> {
    input: std::iter::Peekable<std::str::Chars<'a>>,
}

impl<'a> Lexer<'a> {
    pub(super) fn new(input: &'a str) -> Self {
        Lexer {
            input: input.chars().peekable(),
        }
    }

    fn next_token(&mut self) -> Result<Token> {
        self.skip_whitespace();
        match self.input.peek().cloned() {
            Some('+') => {
                self.input.next();
                Ok(Token::Plus)
            }
            Some('-') => {
                self.input.next();
                Ok(Token::Minus)
            }
            Some('*') => {
                self.input.next();
                Ok(Token::Star)
            }
            Some('/') => {
                self.input.next();
                Ok(Token::Slash)
            }
            Some('^') => {
                self.input.next();
                Ok(Token::Caret)
            }
            Some('(') => {
                self.input.next();
                Ok(Token::LParen)
            }
            Some(')') => {
                self.input.next();
                Ok(Token::RParen)
            }
            Some(c) if c.is_ascii_digit() => self.parse_number(),
            Some(c) if c.is_alphabetic() => self.parse_identifier(),
            Some(c) => Err(AlgebraicError::UnexpectedCharacter(c)),
            None => Ok(Token::Eof),
        }
    }

    fn parse_number(&mut self) -> Result<Token> {
        let mut numer_str = String::new();
        while let Some(&c) = self.input.peek() {
            if c.is_ascii_digit() {
                numer_str.push(self.input.next().unwrap());
            } else {
                break;
            }
        }
        let numer = numer_str
            .parse::<i64>()
            .map_err(|_| AlgebraicError::InvalidNumber(numer_str.clone()))?;

        Ok(Token::Number(Rational::new(numer, 1)))
    }

    fn parse_identifier(&mut self) -> Result<Token> {
        let mut ident = String::new();
        while let Some(&c) = self.input.peek() {
            if c.is_alphanumeric() {
                ident.push(self.input.next().unwrap());
            } else {
                break;
            }
        }
        Ok(Token::Identifier(ident))
    }

    pub(super) fn all_tokens(mut self) -> Result<Vec<Token>> {
        let mut tokens = Vec::new();
        loop {
            let token = self.next_token()?;
            if token == Token::Eof {
                tokens.push(Token::Eof);
                break;
            }
            tokens.push(token);
        }
        Ok(tokens)
    }

    fn skip_whitespace(&mut self) {
        while let Some(&c) = self.input.peek() {
            if c.is_whitespace() {
                self.input.next();
            } else {
                break;
            }
        }
    }
}
