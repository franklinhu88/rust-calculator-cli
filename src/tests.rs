// src/tests.rs
use crate::evaluate_expression;
use crate::evaluator::Evaluator;
use crate::parser::{tokenize, Token};

const EPS: f64 = 1e-9;

fn approx_eq(a: f64, b: f64) -> bool {
    (a - b).abs() < EPS
}

#[test]
fn tokenizer_numbers_and_ops() {
    let toks = tokenize("3 + 4.5 * x - (y1 / 2)").expect("tokenize failed");
    // Basic structural checks:
    assert!(matches!(toks[0], Token::Number(n) if approx_eq(n, 3.0)));
    assert!(matches!(toks[1], Token::Op('+')));
    assert!(matches!(toks[2], Token::Number(n) if approx_eq(n, 4.5)));
    // ensure identifiers are captured
    assert!(matches!(
        toks.iter()
            .any(|t| matches!(t, Token::Ident(s) if s == "x")),
        true
    ));
}

#[test]
fn simple_arithmetic() {
    assert!(approx_eq(evaluate_expression("1 + 2").unwrap(), 3.0));
    assert!(approx_eq(evaluate_expression("2 * 3 + 1").unwrap(), 7.0));
    assert!(approx_eq(evaluate_expression("2 + 3 * 4").unwrap(), 14.0));
}

#[test]
fn operator_precedence() {
    // multiplication before addition
    assert!(approx_eq(evaluate_expression("2 + 3 * 4").unwrap(), 14.0));
    // left-to-right for + and -
    assert!(approx_eq(evaluate_expression("10 - 3 - 2").unwrap(), 5.0)); // (10 - 3) - 2
}

#[test]
fn parentheses_affect_order() {
    assert!(approx_eq(evaluate_expression("(2 + 3) * 4").unwrap(), 20.0));
    // nested parentheses
    assert!(approx_eq(
        evaluate_expression("((1 + 2) * (3 + 1))").unwrap(),
        12.0
    ));
}

#[test]
fn assignment_and_variable_usage() {
    let mut ev = Evaluator::new();
    // assign x = 5
    let v = ev.evaluate("x = 5").expect("assignment failed");
    assert!(approx_eq(v, 5.0));
    // use x
    let v2 = ev.evaluate("x * 3").expect("use variable failed");
    assert!(approx_eq(v2, 15.0));
    // reassign
    ev.evaluate("x = 2 + 1").unwrap();
    assert!(approx_eq(ev.evaluate("x * 2").unwrap(), 6.0));
}

#[test]
fn unknown_variable_errors() {
    let mut ev = Evaluator::new();
    let res = ev.evaluate("nope + 1");
    assert!(res.is_err());
    let err = res.unwrap_err();
    assert!(err.contains("Unknown variable"));
}

#[test]
fn mismatched_parentheses_error() {
    let res = evaluate_expression("1 + (2 * 3");
    assert!(res.is_err());
    let msg = res.unwrap_err();
    assert!(msg.to_lowercase().contains("mismatched"));
}

#[test]
fn division_by_zero_behavior() {
    // Current implementation uses f64 division with no explicit error; result should be inf
    let v = evaluate_expression("1 / 0").expect("division returned Err unexpectedly");
    assert!(v.is_infinite());
}

#[test]
fn complex_expression() {
    let expr = "3 + 4 * 2 / ( 1 - 5 )";
    let val = evaluate_expression(expr).expect("complex expression failed");
    // compute expected value in double-check way
    let expected = 3.0 + 4.0 * 2.0 / (1.0 - 5.0);
    assert!(approx_eq(val, expected));
}

#[test]
fn whitespace_and_tokenization() {
    let toks = tokenize("   x  =   12   +   3 ").unwrap();
    // Expect tokens to include Ident, Op('='), Number...
    assert!(matches!(toks[0], Token::Ident(ref s) if s == "x"));
    assert!(matches!(toks[1], Token::Op('=')));
}

#[test]
fn invalid_assignment_syntax() {
    let mut ev = Evaluator::new();
    // assignment with wrong LHS should error
    let r = ev.evaluate("1 = 2");
    assert!(r.is_err());
}

#[test]
fn test_exponentiation() {
    assert!(approx_eq(evaluate_expression("2 ^ 3").unwrap(), 8.0));
    assert!(approx_eq(evaluate_expression("2 ^ 3 ^ 2").unwrap(), 512.0)); // right-associative
}

#[test]
fn test_modulo() {
    assert!(approx_eq(evaluate_expression("10 % 3").unwrap(), 1.0));
    assert!(approx_eq(evaluate_expression("20 % 5").unwrap(), 0.0));
}

#[test]
fn test_unary_operators() {
    assert!(approx_eq(evaluate_expression("-5").unwrap(), -5.0));
    assert!(approx_eq(evaluate_expression("+7").unwrap(), 7.0));
    assert!(approx_eq(evaluate_expression("-(3 + 2)").unwrap(), -5.0));
    assert!(approx_eq(evaluate_expression("-2 ^ 3").unwrap(), -8.0));
}

#[test]
fn test_functions() {
    assert!(approx_eq(
        evaluate_expression("sin(3.14159265 / 2)").unwrap(),
        1.0
    ));
    assert!(approx_eq(evaluate_expression("cos(0)").unwrap(), 1.0));
    assert!(approx_eq(evaluate_expression("sqrt(16)").unwrap(), 4.0));
    assert!(approx_eq(evaluate_expression("log(100)").unwrap(), 2.0));
}
