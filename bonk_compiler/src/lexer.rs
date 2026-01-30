// a lexer for bonk

use crate::types::NumberType;  

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Id(String),
    Number(NumberType),
    LParen,
    RParen,
    Equals
}

pub fn lex(input: &str) -> Vec<Token> {
    // lexes an input into tokens
    let mut tokens = Vec::new();
    let mut chars = input.chars().peekable();

    while let Some(&ch) = chars.peek() {
        match ch {
            ' ' | '\n' | '\r' | '\t'  => {
                chars.next(); // skip whitespace
            }
            '#' => {
                // Skip comments until end of line
                while let Some(&c) = chars.peek() {
                    chars.next();
                    if c == '\n' {
                        break;
                    }
                }
            }
            '(' => {
                tokens.push(Token::LParen);
                chars.next();
            }     
            ')' => {
                tokens.push(Token::RParen);
                chars.next();
            }
            '=' => {
                tokens.push(Token::Equals);
                chars.next();
            }
            '0'..='9' => {
                let mut num = String::new();
                while let Some(&d) = chars.peek() {
                    if d.is_numeric() {
                        num.push(d);
                        chars.next();
                    } else {
                        break;
                    }
                }
                tokens.push(Token::Number(num.parse().unwrap()));
            }
            _ if ch.is_alphabetic() => {
                // identifiers
                let mut id = String::new();
                while let Some(&ch) = chars.peek() {
                    if ch.is_alphanumeric() || ch == '_' {
                        id.push(ch);
                        chars.next();
                    } else {
                        break;
                    }
                }
                tokens.push(Token::Id(id));
            }
            _ => {
                panic!("Unexpected character: {}", ch);
            }
        }
    }

    tokens
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_lex() {
        let input = "(foo = 42)";
        let tokens = lex(input);
        let expected = vec![
            Token::LParen, 
            Token::Id("foo".to_string()), 
            Token::Equals,
            Token::Number(42), 
            Token::RParen
        ];
        assert_eq!(tokens, expected);
    }
}


