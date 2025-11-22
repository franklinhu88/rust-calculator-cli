//! Tokenizer module for RustyCalc.
//!
//! This module is responsible for converting raw input strings into
//! a sequence of [`Token`] values. Tokenization is the first stage of the
//! expression evaluation pipeline, preceding parsing and execution.
//!
//! The tokenizer supports:
//! - Numeric literals (including decimals and scientific notation)
//! - Built-in math functions (e.g., `sin`, `cos`, `sqrt`, `ln`, `log`)
//! - Operators (`+`, `-`, `*`, `/`, `=`, `^`, `%`)
//! - Identifiers for variables
//! - Parentheses
//!
//! Invalid input (such as unsupported consecutive operators) is detected
//! early and returned as an error.

use lazy_static::lazy_static;
use regex::Regex;

lazy_static! {
    /// Regular expression defining all supported lexical elements.
    ///
    /// This regex uses expanded mode (`?x`) for readability. It captures:
    /// - Numbers with optional decimal and scientific notation
    /// - Function names
    /// - Operators
    /// - Identifiers
    /// - Parentheses
    static ref TOKEN_RE: Regex = Regex::new(
        r"(?x)
        (?P<number>\d+(\.\d+)?([eE][+-]?\d+)?) |  # numbers with optional scientific notation
        (?P<func>sin|cos|sqrt|ln|log) |              # math functions
        (?P<op>[+\-*/=^%]) |                         # operators including ^ and %
        (?P<ident>[a-zA-Z_][a-zA-Z0-9_]*) |          # variables
        (?P<paren>[()])"
    )
    .unwrap();
}

/// The set of tokens produced by the tokenizer.
#[derive(Debug, Clone)]
pub enum Token {
    /// A numeric literal.
    Number(f64),
    /// A variable name.
    Ident(String),
    /// A mathematical function name.
    Func(String),
    /// A standard operator.
    Op(char),
    /// A parenthesis `(` or `)`.
    Paren(char),
    /// A unary operator (e.g., unary `-`).
    UnaryOp(char),
}

/// Convert an input string into a sequence of lexical tokens.
///
/// # Arguments
/// * `input` - Raw input expression text.
///
/// # Returns
/// * `Ok(Vec<Token>)` — Successfully tokenized list of tokens.
/// * `Err(String)` — If invalid operator sequences or malformed tokens appear.
///
/// This function iterates through all regex captures and assigns them
/// to the appropriate [`Token`] variant. It also performs validation,
/// rejecting invalid repeated operators such as `**` or `++` (except
/// for valid unary `+` or `-`).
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

    // Detect illegal consecutive operators, such as `*/` or `%%`.
    // Unary + or - is allowed, so those are exempted.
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
