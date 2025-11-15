use std::collections::HashMap;

use crate::parser::{tokenize, Token};

pub struct Evaluator {
    pub vars: HashMap<String, f64>,
}

impl Evaluator {
    pub fn new() -> Self {
        Evaluator {
            vars: HashMap::new(),
        }
    }

    pub fn evaluate(&mut self, input: &str) -> Result<f64, String> {
        let tokens = tokenize(input)?;

        // Handle assignment: x = ...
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

        // Normal expression: convert to RPN then evaluate
        let rpn = infix_to_rpn(&tokens)?;
        eval_rpn(&rpn, &self.vars)
    }
}

fn precedence(op: char) -> i32 {
    match op {
        '+' | '-' => 1,
        '*' | '/' => 2,
        _ => 0,
    }
}

fn infix_to_rpn(tokens: &[Token]) -> Result<Vec<Token>, String> {
    let mut output: Vec<Token> = vec![];
    let mut ops: Vec<char> = vec![];

    for token in tokens {
        match token {
            Token::Number(_) | Token::Ident(_) => {
                output.push(token.clone());
            }
            Token::Op(op) => {
                while let Some(top) = ops.last() {
                    if precedence(*top) >= precedence(*op) {
                        output.push(Token::Op(ops.pop().unwrap()));
                    } else {
                        break;
                    }
                }
                ops.push(*op);
            }
            Token::Paren('(') => {
                ops.push('(');
            }
            Token::Paren(')') => {
                while let Some(top) = ops.pop() {
                    if top == '(' {
                        break;
                    }
                    output.push(Token::Op(top));
                }
            }
            _ => {}
        }
    }

    while let Some(op) = ops.pop() {
        if op == '(' {
            return Err("Mismatched parentheses".to_string());
        }
        output.push(Token::Op(op));
    }

    Ok(output)
}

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
            _ => {}
        }
    }

    stack.pop().ok_or("Invalid RPN expression".to_string())
}

fn apply_op(a: f64, b: f64, op: char) -> Result<f64, String> {
    match op {
        '+' => Ok(a + b),
        '-' => Ok(a - b),
        '*' => Ok(a * b),
        '/' => Ok(a / b),
        _ => Err(format!("Unknown operator '{}'", op)),
    }
}
