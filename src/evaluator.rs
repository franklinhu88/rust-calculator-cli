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

fn preprocess_unary(tokens: &[Token]) -> Vec<Token> {
    let mut processed = vec![];
    let mut prev: Option<&Token> = None;

    for token in tokens {
        match token {
            Token::Op(op) if (*op == '+' || *op == '-') &&
                             (prev.is_none() || matches!(prev.unwrap(), Token::Op(_) | Token::Paren('('))) =>
            {
                processed.push(Token::UnaryOp(*op));
            }
            _ => processed.push(token.clone()),
        }
        prev = Some(token);
    }

    processed
}

fn is_right_associative(op: char) -> bool {
    op == '^'
}

fn precedence(op: char) -> i32 {
    match op {
        '+' | '-' => 1,
        '*' | '/' | '%' => 2,
        '^' => 3,
        _ => 0,
    }
}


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
                                || (precedence(*top_op) == precedence(op) && !is_right_associative(op))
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
                let arg = stack.pop().ok_or(format!("Missing argument for function '{}'", name))?;
                let value = match name.as_str() {
                    "sin" => arg.sin(),
                    "cos" => arg.cos(),
                    "tan" => arg.tan(),
                    "sqrt" => arg.sqrt(),
                    "ln"  => arg.ln(),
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