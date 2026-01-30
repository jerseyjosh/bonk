use crate::lexer::Token;
use crate::types::NumberType;

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    // a bonk expression
    Number(NumberType),
    Id(String), // identifier
    FunctionCall(String, Vec<Expr>), // name + args
    If(Box<Expr>, Box<Expr>, Box<Expr>), // condition, then, else
    Let(String, Box<Expr>), // variable name, value
    While(Box<Expr>, Vec<Expr>), // condition, body (multiple expressions)
    Block(Vec<Expr>) // sequence of expressions, returns last value
}

#[derive(Debug, Clone, PartialEq)]
pub struct Function {
    pub name: String,
    pub body: Expr
}

#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub functions: Vec<Function>
}

pub fn parse(tokens: Vec<Token>) -> Program {
    let mut parser = Parser { tokens, pos: 0 };
    parser.parse_program()
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn current(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }
    
    fn advance(&mut self) -> Option<Token> {
        let token = self.tokens.get(self.pos).cloned();
        self.pos += 1;
        token
    }
    
    fn parse_program(&mut self) -> Program {
        let mut functions = Vec::new();
        while self.current().is_some() {
            functions.push(self.parse_function());
        }
        Program { functions }
    }
    
    fn parse_function(&mut self) -> Function {
        // Expect: name = body
        let name = match self.advance() {
            Some(Token::Id(n)) => n,
            _ => panic!("Expected function name"),
        };
        
        match self.advance() {
            Some(Token::Equals) => {},
            _ => panic!("Expected ="),
        }
        
        let body = self.parse_expr();
        Function { name, body }
    }
    
    fn parse_expr(&mut self) -> Expr {
        match self.current() {
            Some(Token::Number(n)) => {
                let num = *n;
                self.advance();
                Expr::Number(num)
            }
            Some(Token::LParen) => {
                self.advance(); // consume '('
                
                let func_name = match self.advance() {
                    Some(Token::Id(name)) => name,
                    _ => panic!("Expected function name after ("),
                };
                
                let mut args = Vec::new();
                while let Some(token) = self.current() {
                    if token == &Token::RParen {
                        break;
                    }
                    args.push(self.parse_expr());
                }
                
                self.advance(); // consume ')'
                
                // Special handling for control flow and special forms
                match func_name.as_str() {
                    "if" => {
                        if args.len() != 3 {
                            panic!("if expects 3 arguments: condition, then, else");
                        }
                        Expr::If(Box::new(args[0].clone()), Box::new(args[1].clone()), Box::new(args[2].clone()))
                    }
                    "let" => {
                        if args.len() != 2 {
                            panic!("let expects 2 arguments: variable name and value");
                        }
                        let var_name = match &args[0] {
                            Expr::Id(name) => name.clone(),
                            _ => panic!("let expects identifier as first argument"),
                        };
                        Expr::Let(var_name, Box::new(args[1].clone()))
                    }
                    "while" => {
                        if args.len() < 2 {
                            panic!("while expects condition and body");
                        }
                        let condition = Box::new(args[0].clone());
                        let body = args[1..].to_vec();
                        Expr::While(condition, body)
                    }
                    "block" => {
                        Expr::Block(args)
                    }
                    _ => Expr::FunctionCall(func_name, args)
                }
            }
            Some(Token::Id(id)) => {
                let name = id.clone();
                self.advance();
                Expr::Id(name)
            }
            _ => panic!("Unexpected token: {:?}", self.current()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_parse_simple_function() {
        let tokens = vec![
            Token::Id("foo".to_string()),
            Token::Equals,
            Token::Number(42),
        ];
        let program = parse(tokens);
        assert_eq!(program.functions.len(), 1);
        assert_eq!(program.functions[0].name, "foo");
        assert_eq!(program.functions[0].body, Expr::Number(42));
    }
    
    #[test]
    fn test_parse_function_call() {
        let tokens = vec![
            Token::Id("main".to_string()),
            Token::Equals,
            Token::LParen,
            Token::Id("add".to_string()),
            Token::Number(10),
            Token::Number(20),
            Token::RParen,
        ];
        let program = parse(tokens);
        assert_eq!(program.functions[0].name, "main");
        assert_eq!(
            program.functions[0].body,
            Expr::FunctionCall(
                "add".to_string(),
                vec![Expr::Number(10), Expr::Number(20)]
            )
        );
    }
    
    #[test]
    fn test_parse_if() {
        // main = (if 1 2 3)
        let tokens = vec![
            Token::Id("main".to_string()),
            Token::Equals,
            Token::LParen,
            Token::Id("if".to_string()),
            Token::Number(1),
            Token::Number(2),
            Token::Number(3),
            Token::RParen,
        ];
        let program = parse(tokens);
        assert_eq!(
            program.functions[0].body,
            Expr::If(
                Box::new(Expr::Number(1)),
                Box::new(Expr::Number(2)),
                Box::new(Expr::Number(3))
            )
        );
    }
    
    #[test]
    fn test_parse_nested_calls() {
        // main = (print (add 5 10))
        let tokens = vec![
            Token::Id("main".to_string()),
            Token::Equals,
            Token::LParen,
            Token::Id("print".to_string()),
            Token::LParen,
            Token::Id("add".to_string()),
            Token::Number(5),
            Token::Number(10),
            Token::RParen,
            Token::RParen,
        ];
        let program = parse(tokens);
        assert_eq!(
            program.functions[0].body,
            Expr::FunctionCall(
                "print".to_string(),
                vec![Expr::FunctionCall(
                    "add".to_string(),
                    vec![Expr::Number(5), Expr::Number(10)]
                )]
            )
        );
    }
}
