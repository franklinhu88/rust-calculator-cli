//! Expression evaluation module.
//!
//! This module implements the evaluation engine for the calculator,
//! including:
//!
//! - Assignments (e.g., `x = 5`)
//! - Variable storage and lookup
//! - Operator precedence and associativity
//! - Unary operators (`+`, `-`)
//! - Function calls (`sin`, `cos`, `tan`, `sqrt`, `ln`, `log`, `exp`)
//! - Conversion from infix notation to Reverse Polish Notation (RPN)
//! - RPN evaluation
//!
//! The evaluator uses a variation of the **Shunting Yard Algorithm** to
//! convert infix tokens to RPN, then evaluates the RPN expression over
//! the stored variable environment.

use crate::parser::{tokenize, Token};
use std::collections::HashMap;

/// Evaluates expressions and stores variable bindings.
///
/// The `Evaluator` maintains a mapping from variable names to numeric values.
/// It supports:
/// - Assignments: `x = 10`
/// - Reuse of variables: `x + 3`
/// - Standard arithmetic and functions via the evaluation pipeline.
pub struct Evaluator {
    /// A map of variable names to their current values.
    pub vars: HashMap<String, f64>,
}

impl Evaluator {
    /// Creates a new empty evaluator with no stored variables.
    pub fn new() -> Self {
        Evaluator {
            vars: HashMap::new(),
        }
    }

    /// Evaluates an input string expression.
    ///
    /// This function:
    /// 1. Tokenizes the input.
    /// 2. Detects and handles assignment (e.g., `x = 5`).
    /// 3. Converts the expression to RPN.
    /// 4. Evaluates the resulting RPN expression.
    ///
    /// # Errors
    /// Returns `Err` for:
    /// - Invalid assignment syntax
    /// - Unknown variables
    /// - Mismatched parentheses
    /// - Unknown operators or functions
    pub fn evaluate(&mut self, input: &str) -> Result<f64, String> {
        let tokens = tokenize(input)?;

        // Detect assignment: IDENT = expression
        if let Some(eq_pos) = tokens.iter().position(|t| matches!(t, Token::Op('='))) {
            if eq_pos == 1 {
                if let Token::Ident(name) = &tokens[0] {
                    let rhs = &input[input.find('=').unwrap() + 1..];
                    let value = self.evaluate(rhs)?;
                    self.vars.insert(name.clone(), value);
                    return Ok(value);
                }
            }
            return Err("Invalid assignment syntax".to_string());
        }

        let rpn = infix_to_rpn(&tokens)?;
        eval_rpn(&rpn, &self.vars)
    }
}

/// Converts leading `+` or `-` into unary operator tokens.
///
/// This is required for expressions like:
/// - `-5`
/// - `-(3 + 2)`
/// - `2 * -3`
///
/// The function scans the stream and replaces ambiguous `+`/`-`
/// with explicit `UnaryOp` tokens when appropriate.
fn preprocess_unary(tokens: &[Token]) -> Vec<Token> {
    let mut processed = vec![];
    let mut prev: Option<&Token> = None;

    for token in tokens {
        match token {
            Token::Op(op)
                if (*op == '+' || *op == '-')
                    && (prev.is_none()
                        || matches!(prev.unwrap(), Token::Op(_) | Token::Paren('('))) =>
            {
                processed.push(Token::UnaryOp(*op));
            }
            _ => processed.push(token.clone()),
        }
        prev = Some(token);
    }

    processed
}

/// Returns whether an operator is right-associative.
///
/// Only exponentiation (`^`) is right-associative.
fn is_right_associative(op: char) -> bool {
    op == '^'
}

/// Returns the precedence of an operator.
///
/// Higher values bind more tightly.
fn precedence(op: char) -> i32 {
    match op {
        '+' | '-' => 1,
        '*' | '/' | '%' => 2,
        '^' => 3,
        _ => 0,
    }
}

/// Converts infix tokens into Reverse Polish Notation (RPN) using
/// the Shunting Yard Algorithm.
///
/// Supports:
/// - Unary operators
/// - Parentheses
/// - Functions
/// - Precedence and associativity rules
///
/// # Errors
/// Returns `Err` for mismatched parentheses or unexpected tokens.
fn infix_to_rpn(tokens: &[Token]) -> Result<Vec<Token>, String> {
    let tokens = preprocess_unary(tokens);
    let mut output: Vec<Token> = vec![];
    let mut ops: Vec<Token> = vec![];

    for token in tokens {
        match token {
            Token::Number(_) | Token::Ident(_) => output.push(token.clone()),

            Token::UnaryOp(_) | Token::Func(_) => ops.push(token.clone()),

            Token::Op(op) => {
                while let Some(top) = ops.last() {
                    match top {
                        Token::Op(top_op) => {
                            if precedence(*top_op) > precedence(op)
                                || (precedence(*top_op) == precedence(op)
                                    && !is_right_associative(op))
                            {
                                output.push(ops.pop().unwrap());
                            } else {
                                break;
                            }
                        }
                        Token::UnaryOp(_) | Token::Func(_) => output.push(ops.pop().unwrap()),
                        _ => break,
                    }
                }
                ops.push(token.clone());
            }

            Token::Paren('(') => ops.push(token.clone()),

            Token::Paren(')') => {
                while let Some(top) = ops.pop() {
                    match top {
                        Token::Paren('(') => {
                            // If a function is on top of the stack, emit it
                            if let Some(Token::Func(_)) = ops.last() {
                                output.push(ops.pop().unwrap());
                            }
                            break;
                        }
                        _ => output.push(top),
                    }
                }
            }

            Token::Paren(_) => return Err("Unexpected parenthesis".to_string()),
        }
    }

    while let Some(op) = ops.pop() {
        if let Token::Paren('(') = op {
            return Err("Mismatched parentheses".to_string());
        }
        output.push(op);
    }

    Ok(output)
}

/// Evaluates a Reverse Polish Notation expression.
///
/// Supported features:
/// - Binary arithmetic operators
/// - Unary prefix operators
/// - Functions (sin, cos, tan, sqrt, ln, log10, exp)
/// - Variable lookup
///
/// # Errors
/// Returns `Err` for missing operands, unknown variables, or unknown functions.
fn eval_rpn(rpn: &[Token], vars: &HashMap<String, f64>) -> Result<f64, String> {
    let mut stack: Vec<f64> = vec![];

    for token in rpn {
        match token {
            Token::Number(n) => stack.push(*n),

            Token::Ident(id) => {
                let value = vars.get(id).ok_or(format!("Unknown variable '{}'", id))?;
                stack.push(*value);
            }

            Token::Op(op) => {
                let b = stack.pop().ok_or("Missing operand")?;
                let a = stack.pop().ok_or("Missing operand")?;
                stack.push(apply_op(a, b, *op)?);
            }

            Token::UnaryOp(op) => {
                let a = stack.pop().ok_or("Missing operand for unary operator")?;
                match op {
                    '-' => stack.push(-a),
                    '+' => stack.push(a),
                    _ => return Err(format!("Unknown unary operator '{}'", op)),
                }
            }

            Token::Func(name) => {
                let arg = stack
                    .pop()
                    .ok_or(format!("Missing argument for function '{}'", name))?;
                let value = match name.as_str() {
                    "sin" => arg.sin(),
                    "cos" => arg.cos(),
                    "tan" => arg.tan(),
                    "sqrt" => arg.sqrt(),
                    "ln" => arg.ln(),
                    "log" => arg.log10(),
                    "exp" => arg.exp(),
                    _ => return Err(format!("Unknown function '{}'", name)),
                };
                stack.push(value);
            }

            _ => {}
        }
    }

    stack.pop().ok_or("Invalid RPN expression".to_string())
}

/// Applies a binary operator to two operands.
///
/// Supports the basic arithmetic operators and exponentiation.
///
/// # Errors
/// Returns `Err` for unknown operators.
fn apply_op(a: f64, b: f64, op: char) -> Result<f64, String> {
    match op {
        '+' => Ok(a + b),
        '-' => Ok(a - b),
        '*' => Ok(a * b),
        '/' => Ok(a / b),
        '%' => Ok(a % b),
        '^' => Ok(a.powf(b)),
        _ => Err(format!("Unknown operator '{}'", op)),
    }
}
