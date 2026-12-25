//! Evaluating an expression as it is parsed, by recursive descent.

use crate::{
    Error,
    token::{Token, tokenize},
};

/// Evaluates an expression; `ans` refers to `previous`.
///
/// # Errors
///
/// When it cannot be parsed, divides by zero or has no finite result.
pub fn evaluate(expression: &str, previous: f64) -> Result<f64, Error> {
    let tokens = tokenize(expression)?;
    let mut parser = Parser {
        tokens: &tokens,
        pos: 0,
        ans: previous,
    };
    let value = parser.sum()?;
    if let Some(token) = tokens.get(parser.pos) {
        return Err(Error::UnexpectedToken(token.to_string()));
    }
    if value.is_finite() {
        // Avoid showing "-0".
        Ok(if value == 0.0 { 0.0 } else { value })
    } else {
        Err(Error::NotFinite)
    }
}

struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,
    ans: f64,
}

impl Parser<'_> {
    fn peek_op(&self) -> Option<char> {
        match self.tokens.get(self.pos) {
            Some(Token::Op(c)) => Some(*c),
            _ => None,
        }
    }

    fn next(&mut self) -> Result<&Token, Error> {
        let token = self.tokens.get(self.pos).ok_or(Error::UnexpectedEnd)?;
        self.pos += 1;
        Ok(token)
    }

    // sum := product (('+' | '-') product)*
    fn sum(&mut self) -> Result<f64, Error> {
        let mut value = self.product()?;
        while let Some(op @ ('+' | '-')) = self.peek_op() {
            self.pos += 1;
            let rhs = self.product()?;
            value = if op == '+' { value + rhs } else { value - rhs };
        }
        Ok(value)
    }

    // product := unary (('*' | '/' | '%') unary)*
    fn product(&mut self) -> Result<f64, Error> {
        let mut value = self.unary()?;
        while let Some(op @ ('*' | '/' | '%')) = self.peek_op() {
            self.pos += 1;
            let rhs = self.unary()?;
            value = match op {
                '*' => value * rhs,
                _ if rhs == 0.0 => return Err(Error::DivisionByZero),
                '/' => value / rhs,
                _ => value % rhs,
            };
        }
        Ok(value)
    }

    // unary := '-' unary | power
    fn unary(&mut self) -> Result<f64, Error> {
        match self.peek_op() {
            Some('-') => {
                self.pos += 1;
                Ok(-self.unary()?)
            }
            Some('+') => {
                self.pos += 1;
                self.unary()
            }
            _ => self.power(),
        }
    }

    // power := atom ('^' unary)?   (right-associative; -2^2 = -4)
    fn power(&mut self) -> Result<f64, Error> {
        let base = self.atom()?;
        if self.peek_op() == Some('^') {
            self.pos += 1;
            return Ok(base.powf(self.unary()?));
        }
        Ok(base)
    }

    fn atom(&mut self) -> Result<f64, Error> {
        match self.next()?.clone() {
            Token::Number(n) => Ok(n),
            Token::Op('(') => {
                let value = self.sum()?;
                self.expect(')')?;
                Ok(value)
            }
            Token::Name(name) => match name.as_str() {
                "pi" | "π" => Ok(std::f64::consts::PI),
                "e" => Ok(std::f64::consts::E),
                "ans" => Ok(self.ans),
                _ => {
                    let function = function(&name).ok_or(Error::UnknownName(name))?;
                    self.expect('(')?;
                    let argument = self.sum()?;
                    self.expect(')')?;
                    Ok(function(argument))
                }
            },
            token @ Token::Op(_) => Err(Error::UnexpectedToken(token.to_string())),
        }
    }

    fn expect(&mut self, op: char) -> Result<(), Error> {
        match self.next()? {
            Token::Op(c) if *c == op => Ok(()),
            token => Err(Error::UnexpectedToken(token.to_string())),
        }
    }
}

fn function(name: &str) -> Option<fn(f64) -> f64> {
    Some(match name {
        "sqrt" => f64::sqrt,
        "abs" => f64::abs,
        "ln" => f64::ln,
        "log" => f64::log10,
        "sin" => f64::sin,
        "cos" => f64::cos,
        "tan" => f64::tan,
        "asin" => f64::asin,
        "acos" => f64::acos,
        "atan" => f64::atan,
        "floor" => f64::floor,
        "ceil" => f64::ceil,
        "round" => f64::round,
        _ => return None,
    })
}
