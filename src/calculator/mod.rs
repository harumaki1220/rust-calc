pub mod eval;
pub mod lexer;
pub mod parser;

#[derive(Debug, PartialEq)]
pub enum CalcError {
    UnexpectedChar(char),
    UnexpectedToken,
    UnexpectedEnd,
    DivisionByZero,
}
