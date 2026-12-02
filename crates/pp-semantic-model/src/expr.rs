//! The expression of a derived technical metric: arithmetic on its inputs.
//!
//! The grammar is closed: names, numbers, `+ - * /` and parentheses. There is
//! no function and no SQL, so an expression can be compared, and nothing in
//! it reaches an engine unread.

use std::collections::BTreeSet;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    Add,
    Subtract,
    Multiply,
    Divide,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    /// A number, as written.
    Number(String),
    /// The alias of an input.
    Name(String),
    Negate(Box<Expr>),
    Binary {
        operation: Operation,
        left: Box<Expr>,
        right: Box<Expr>,
    },
}

impl Expr {
    /// The names the expression uses.
    pub fn names(&self) -> BTreeSet<&str> {
        let mut names = BTreeSet::new();
        self.collect(&mut names);
        names
    }

    fn collect<'a>(&'a self, names: &mut BTreeSet<&'a str>) {
        match self {
            Expr::Number(_) => {}
            Expr::Name(name) => {
                names.insert(name);
            }
            Expr::Negate(inner) => inner.collect(names),
            Expr::Binary { left, right, .. } => {
                left.collect(names);
                right.collect(names);
            }
        }
    }
}

/// Why a text is not an expression, and where: `position` counts characters
/// from 0.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExprError {
    pub position: usize,
    pub message: String,
}

impl fmt::Display for ExprError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} (at character {})", self.message, self.position + 1)
    }
}

impl std::error::Error for ExprError {}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Token {
    Number(String),
    Name(String),
    Operator(Operation),
    Open,
    Close,
}

/// Deeper nesting than any real formula has; it bounds the parser's stack.
const MAX_DEPTH: usize = 64;

pub fn parse(text: &str) -> Result<Expr, ExprError> {
    let tokens = tokens(text)?;
    let mut parser = Parser {
        tokens: &tokens,
        next: 0,
        end: text.chars().count(),
    };
    let expr = parser.sum(0)?;
    match parser.peek() {
        None => Ok(expr),
        Some((position, Token::Close)) => Err(error(position, "A `)` has no `(` before it")),
        Some((position, _)) => Err(error(position, "An operator is missing here")),
    }
}

fn error(position: usize, message: &str) -> ExprError {
    ExprError {
        position,
        message: message.to_owned(),
    }
}

fn tokens(text: &str) -> Result<Vec<(usize, Token)>, ExprError> {
    let characters: Vec<char> = text.chars().collect();
    let mut tokens = Vec::new();
    let mut at = 0;
    while at < characters.len() {
        let c = characters[at];
        let start = at;
        let token = match c {
            ' ' | '\t' | '\n' | '\r' => {
                at += 1;
                continue;
            }
            '+' => Token::Operator(Operation::Add),
            '-' => Token::Operator(Operation::Subtract),
            '*' => Token::Operator(Operation::Multiply),
            '/' => Token::Operator(Operation::Divide),
            '(' => Token::Open,
            ')' => Token::Close,
            '0'..='9' => {
                while at < characters.len() && characters[at].is_ascii_digit() {
                    at += 1;
                }
                if at < characters.len() && characters[at] == '.' {
                    at += 1;
                    if !characters.get(at).is_some_and(char::is_ascii_digit) {
                        return Err(error(at, "A digit is expected after the decimal point"));
                    }
                    while at < characters.len() && characters[at].is_ascii_digit() {
                        at += 1;
                    }
                }
                if characters
                    .get(at)
                    .is_some_and(|c| c.is_ascii_alphabetic() || *c == '_' || *c == '.')
                {
                    return Err(error(at, "A number ends here; a name cannot start with a digit"));
                }
                tokens.push((start, Token::Number(characters[start..at].iter().collect())));
                continue;
            }
            'a'..='z' => {
                while at < characters.len()
                    && (characters[at].is_ascii_lowercase()
                        || characters[at].is_ascii_digit()
                        || characters[at] == '_')
                {
                    at += 1;
                }
                tokens.push((start, Token::Name(characters[start..at].iter().collect())));
                continue;
            }
            other => {
                return Err(error(
                    start,
                    &format!(
                        "`{other}` is not part of an expression: names, numbers, `+ - * /` and parentheses are"
                    ),
                ))
            }
        };
        tokens.push((start, token));
        at += 1;
    }
    Ok(tokens)
}

struct Parser<'a> {
    tokens: &'a [(usize, Token)],
    next: usize,
    end: usize,
}

impl Parser<'_> {
    fn peek(&self) -> Option<(usize, &Token)> {
        self.tokens.get(self.next).map(|(at, token)| (*at, token))
    }

    fn sum(&mut self, depth: usize) -> Result<Expr, ExprError> {
        let mut left = self.product(depth)?;
        while let Some((_, Token::Operator(operation @ (Operation::Add | Operation::Subtract)))) =
            self.peek()
        {
            let operation = *operation;
            self.next += 1;
            let right = self.product(depth)?;
            left = Expr::Binary {
                operation,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn product(&mut self, depth: usize) -> Result<Expr, ExprError> {
        let mut left = self.unary(depth)?;
        while let Some((
            _,
            Token::Operator(operation @ (Operation::Multiply | Operation::Divide)),
        )) = self.peek()
        {
            let operation = *operation;
            self.next += 1;
            let right = self.unary(depth)?;
            left = Expr::Binary {
                operation,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn unary(&mut self, depth: usize) -> Result<Expr, ExprError> {
        if depth > MAX_DEPTH {
            let at = self.peek().map_or(self.end, |(at, _)| at);
            return Err(error(at, "The expression is nested too deeply"));
        }
        match self.peek() {
            Some((_, Token::Operator(Operation::Subtract))) => {
                self.next += 1;
                Ok(Expr::Negate(Box::new(self.unary(depth + 1)?)))
            }
            Some((_, Token::Number(number))) => {
                let number = number.clone();
                self.next += 1;
                Ok(Expr::Number(number))
            }
            Some((_, Token::Name(name))) => {
                let name = name.clone();
                self.next += 1;
                if let Some((at, Token::Open)) = self.peek() {
                    return Err(error(
                        at,
                        &format!("`{name}(` reads as a function, and an expression has none"),
                    ));
                }
                Ok(Expr::Name(name))
            }
            Some((open, Token::Open)) => {
                self.next += 1;
                let inner = self.sum(depth + 1)?;
                match self.peek() {
                    Some((_, Token::Close)) => {
                        self.next += 1;
                        Ok(inner)
                    }
                    _ => Err(error(open, "This `(` is not closed")),
                }
            }
            Some((at, _)) => Err(error(at, "A name, a number or `(` is expected here")),
            None => Err(error(
                self.end,
                "The expression ends where a name or a number is expected",
            )),
        }
    }
}
