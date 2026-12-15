use super::CalcError;
use super::lexer::Token;

#[derive(Debug, PartialEq)]
pub enum Expr {
    Number(i32),
    Add(Box<Expr>, Box<Expr>),
    Sub(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
}

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Parser { tokens, pos: 0 }
    }

    pub fn parse(&mut self) -> Result<Expr, CalcError> {
        let expr = self.expr()?;
        if self.pos != self.tokens.len() {
            return Err(CalcError::UnexpectedToken);
        }
        Ok(expr)
    }

    fn expr(&mut self) -> Result<Expr, CalcError> {
        let mut left = self.term()?;
        while self.pos < self.tokens.len() {
            match self.tokens[self.pos] {
                Token::Plus => {
                    self.pos += 1;
                    let right = self.term()?;
                    left = Expr::Add(Box::new(left), Box::new(right));
                }
                Token::Minus => {
                    self.pos += 1;
                    let right = self.term()?;
                    left = Expr::Sub(Box::new(left), Box::new(right));
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn term(&mut self) -> Result<Expr, CalcError> {
        let mut left = self.factor()?;

        while self.pos < self.tokens.len() {
            match self.tokens[self.pos] {
                Token::Star => {
                    self.pos += 1;
                    let right = self.factor()?;
                    left = Expr::Mul(Box::new(left), Box::new(right));
                }
                Token::Slash => {
                    self.pos += 1;
                    let right = self.factor()?;
                    left = Expr::Div(Box::new(left), Box::new(right));
                }
                _ => break,
            }
        }

        Ok(left)
    }

    fn factor(&mut self) -> Result<Expr, CalcError> {
        if self.pos >= self.tokens.len() {
            return Err(CalcError::UnexpectedEnd);
        }
        match &self.tokens[self.pos] {
            Token::Number(n) => {
                self.pos += 1;
                Ok(Expr::Number(*n))
            }
            Token::LParen => {
                self.pos += 1;
                let ans = self.expr()?;
                if self.pos >= self.tokens.len() {
                    return Err(CalcError::UnexpectedEnd);
                } else if self.tokens[self.pos] != Token::RParen {
                    return Err(CalcError::UnexpectedToken);
                }
                self.pos += 1;
                Ok(ans)
            }
            Token::Minus => {
                self.pos += 1;
                Ok(Expr::Sub(
                    Box::new(Expr::Number(0)),
                    Box::new(self.factor()?),
                ))
            }
            _ => Err(CalcError::UnexpectedToken),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::lexer::tokenize;
    use super::*;

    fn parse(input: &str) -> Expr {
        Parser::new(tokenize(input).unwrap()).parse().unwrap()
    }

    fn parse_err(input: &str) -> Result<Expr, CalcError> {
        Parser::new(tokenize(input).unwrap()).parse()
    }

    #[test]
    fn test_number() {
        assert_eq!(parse("1"), Expr::Number(1));
    }

    #[test]
    fn test_add() {
        assert_eq!(
            parse("1 + 2"),
            Expr::Add(Box::new(Expr::Number(1)), Box::new(Expr::Number(2)))
        )
    }

    #[test]
    fn test_precedence() {
        assert_eq!(
            parse("1 + 2 * 3"),
            Expr::Add(
                Box::new(Expr::Number(1)),
                Box::new(Expr::Mul(
                    Box::new(Expr::Number(2)),
                    Box::new(Expr::Number(3))
                ))
            )
        )
    }

    #[test]
    fn test_paren() {
        assert_eq!(
            parse("(1 + 2) * 3"),
            Expr::Mul(
                Box::new(Expr::Add(
                    Box::new(Expr::Number(1)),
                    Box::new(Expr::Number(2))
                )),
                Box::new(Expr::Number(3))
            )
        )
    }

    #[test]
    fn test_unexpected_end() {
        assert_eq!(parse_err("1 +"), Err(CalcError::UnexpectedEnd));
        assert_eq!(parse_err("(1 + 2"), Err(CalcError::UnexpectedEnd));
    }

    #[test]
    fn test_unexpected_token() {
        assert_eq!(parse_err("+ 1"), Err(CalcError::UnexpectedToken));
        assert_eq!(parse_err("1 + 2)"), Err(CalcError::UnexpectedToken));
    }
}
