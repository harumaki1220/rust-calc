use rust_calc::calculator::CalcError;
use rust_calc::calculator::eval::eval;
use rust_calc::calculator::lexer::tokenize;
use rust_calc::calculator::parser::Parser;
use std::io::{self, Write};

fn calc(input: &str) -> Result<i32, CalcError> {
    let tokens = tokenize(input)?;
    let expr = Parser::new(tokens).parse()?;
    eval(&expr)
}

fn main() {
    loop {
        print!("> ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let input = input.trim();

        if input.is_empty() || input == "exit" {
            break;
        }

        match calc(input) {
            Ok(n) => println!("{}", n),
            Err(e) => println!("エラー: {:?}", e),
        }
    }
}
