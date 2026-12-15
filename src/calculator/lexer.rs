use super::CalcError;

#[derive(Debug, PartialEq)]
pub enum Token {
    Number(i32),
    Plus,
    Minus,
    Star,   // *
    Slash,  // /
    LParen, // (
    RParen, // )
}

pub fn tokenize(input: &str) -> Result<Vec<Token>, CalcError> {
    let chars: Vec<char> = input.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0;

    while i < chars.len() {
        let c = chars[i];
        match c {
            c if c.is_ascii_digit() => {
                let mut buf = String::new();
                while i < chars.len() && chars[i].is_ascii_digit() {
                    buf.push(chars[i]);
                    i += 1
                }
                let num = buf.parse::<i32>().unwrap();
                tokens.push(Token::Number(num));
            }
            '+' => {
                tokens.push(Token::Plus);
                i += 1;
            }
            '-' => {
                tokens.push(Token::Minus);
                i += 1;
            }
            '*' => {
                tokens.push(Token::Star);
                i += 1;
            }
            '/' => {
                tokens.push(Token::Slash);
                i += 1;
            }
            '(' => {
                tokens.push(Token::LParen);
                i += 1;
            }
            ')' => {
                tokens.push(Token::RParen);
                i += 1;
            }
            ' ' => {
                i += 1;
            }

            _ => return Err(CalcError::UnexpectedChar(c)),
        }
    }
    Ok(tokens)
}

#[cfg(test)]
mod tests {
    use super::Token::*;
    use super::*;

    #[test]
    fn test_single_number() {
        assert_eq!(tokenize("1").unwrap(), [Number(1)]);
    }

    #[test]
    fn test_multi_digit() {
        assert_eq!(tokenize("12").unwrap(), [Number(12)]);
    }

    #[test]
    fn test_expression() {
        assert_eq!(tokenize("1 + 2").unwrap(), [Number(1), Plus, Number(2)]);
    }

    #[test]
    fn test_unexpected_char() {
        assert_eq!(tokenize("1 @ 2"), Err(CalcError::UnexpectedChar('@')));
    }
}
