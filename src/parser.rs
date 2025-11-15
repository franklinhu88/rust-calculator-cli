use regex::Regex;
use lazy_static::lazy_static;

lazy_static! {
    static ref TOKEN_RE: Regex = Regex::new(
        r"(?x)
        (?P<number>\d+(\.\d+)?([eE][+-]?\d+)?) |  # numbers with optional scientific notation
        (?P<func>sin|cos|sqrt|ln|log) |          # math functions
        (?P<op>[+\-*/=^%]) |                     # operators including ^ and %
        (?P<ident>[a-zA-Z_][a-zA-Z0-9_]*) |      # variables
        (?P<paren>[()])"
    ).unwrap();
}

#[derive(Debug, Clone)]
pub enum Token {
    Number(f64),
    Ident(String),
    Func(String),
    Op(char),
    Paren(char),
    UnaryOp(char), 
}

pub fn tokenize(input: &str) -> Result<Vec<Token>, String> {
    let mut tokens = vec![];

    for cap in TOKEN_RE.captures_iter(input) {
        if let Some(num) = cap.name("number") {
            tokens.push(Token::Number(num.as_str().parse::<f64>().unwrap()));
        } else if let Some(func) = cap.name("func") {
            tokens.push(Token::Func(func.as_str().to_string()));
        } else if let Some(op) = cap.name("op") {
            tokens.push(Token::Op(op.as_str().chars().next().unwrap()));
        } else if let Some(id) = cap.name("ident") {
            tokens.push(Token::Ident(id.as_str().to_string()));
        } else if let Some(paren) = cap.name("paren") {
            tokens.push(Token::Paren(paren.as_str().chars().next().unwrap()));
        }
    }

    // Check for invalid consecutive operators (except unary + or -)
    for i in 0..tokens.len().saturating_sub(1) {
        if let Token::Op(op1) = tokens[i] {
            if let Token::Op(op2) = tokens[i + 1] {
                if !(op2 == '+' || op2 == '-') {
                    return Err(format!("Invalid consecutive operators: {}{}", op1, op2));
                }
            }
        }
    }

    Ok(tokens)
}
