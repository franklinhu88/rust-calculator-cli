use regex::Regex;
use lazy_static::lazy_static;

lazy_static! {
    static ref TOKEN_RE: Regex = Regex::new(
        r"(?x)
        (?P<number>\d+(\.\d+)?) |
        (?P<op>[+\-*/=]) |
        (?P<ident>[a-zA-Z_][a-zA-Z0-9_]*) |
        (?P<paren>[()])"
    ).unwrap();
}

#[derive(Debug, Clone)]
pub enum Token {
    Number(f64),
    Ident(String),
    Op(char),
    Paren(char),
}

pub fn tokenize(input: &str) -> Result<Vec<Token>, String> {
    let mut tokens = vec![];

    for cap in TOKEN_RE.captures_iter(input) {
        if let Some(num) = cap.name("number") {
            tokens.push(Token::Number(num.as_str().parse().unwrap()));
        } else if let Some(op) = cap.name("op") {
            tokens.push(Token::Op(op.as_str().chars().next().unwrap()));
        } else if let Some(id) = cap.name("ident") {
            tokens.push(Token::Ident(id.as_str().to_string()));
        } else if let Some(paren) = cap.name("paren") {
            tokens.push(Token::Paren(paren.as_str().chars().next().unwrap()));
        }
    }

    Ok(tokens)
}
