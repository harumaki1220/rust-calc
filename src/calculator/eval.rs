use super::CalcError;
use super::parser::Expr;

pub fn eval(expr: &Expr) -> Result<i32, CalcError> {
    match expr {
        Expr::Number(n) => Ok(*n),
        Expr::Add(left, right) => Ok(eval(left)? + eval(right)?),
        Expr::Sub(left, right) => Ok(eval(left)? - eval(right)?),
        Expr::Mul(left, right) => Ok(eval(left)? * eval(right)?),
        Expr::Div(left, right) => {
            let r = eval(right)?;
            if r == 0 {
                Err(CalcError::DivisionByZero)
            } else {
                Ok(eval(left)? / r)
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::super::lexer::tokenize;
    use super::super::parser::Parser;
    use super::*;

    fn calc(input: &str) -> i32 {
        eval(&Parser::new(tokenize(input).unwrap()).parse().unwrap()).unwrap()
    }

    fn calc_err(input: &str) -> Result<i32, CalcError> {
        eval(&Parser::new(tokenize(input).unwrap()).parse().unwrap())
    }

    #[test]
    fn test_number() {
        assert_eq!(calc("42"), 42);
    }

    #[test]
    fn test_add() {
        assert_eq!(calc("1 + 2"), 3);
    }

    #[test]
    fn test_precedence() {
        assert_eq!(calc("1 + 2 * 3"), 7);
    }

    #[test]
    fn test_paren() {
        assert_eq!(calc("(1 + 2) * 3"), 9);
    }

    #[test]
    fn test_division_by_zero() {
        assert_eq!(calc_err("3 / 0"), Err(CalcError::DivisionByZero));
    }

    #[test]
    fn test_unary_minus() {
        assert_eq!(calc("-3"), -3);
        assert_eq!(calc("-(1 + 2)"), -3);
        assert_eq!(calc("100 - -100"), 200);
    }
}
