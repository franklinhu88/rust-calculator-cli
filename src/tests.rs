//! # Unit Tests for RustyCalc
//!
//! This module contains unit tests for the RustyCalc calculator application.
//! It tests the tokenizer, evaluator, operator precedence, variable assignments,
//! unary operators, mathematical functions, and error handling.
//!
//! These tests ensure that expressions are parsed and evaluated correctly and that the calculator handles errors gracefully.

use crate::evaluate_expression;
use crate::evaluator::Evaluator;
use crate::parser::{tokenize, Token};

const EPS: f64 = 1e-9;

/// Helper function to compare floating-point numbers approximately
fn approx_eq(a: f64, b: f64) -> bool {
    (a - b).abs() < EPS
}

/// Test that the tokenizer correctly identifies numbers, operators, parentheses, and variable identifiers
#[test]
fn tokenizer_numbers_and_ops() {
    let toks = tokenize("3 + 4.5 * x - (y1 / 2)").expect("tokenize failed");
    assert!(matches!(toks[0], Token::Number(n) if approx_eq(n, 3.0)));
    assert!(matches!(toks[1], Token::Op('+')));
    assert!(matches!(toks[2], Token::Number(n) if approx_eq(n, 4.5)));
    assert!(matches!(
        toks.iter()
            .any(|t| matches!(t, Token::Ident(s) if s == "x")),
        true
    ));
}

/// Test basic arithmetic operations
#[test]
fn simple_arithmetic() {
    assert!(approx_eq(evaluate_expression("1 + 2").unwrap(), 3.0));
    assert!(approx_eq(evaluate_expression("2 * 3 + 1").unwrap(), 7.0));
    assert!(approx_eq(evaluate_expression("2 + 3 * 4").unwrap(), 14.0));
}

/// Test operator precedence rules
#[test]
fn operator_precedence() {
    // Multiplication before addition
    assert!(approx_eq(evaluate_expression("2 + 3 * 4").unwrap(), 14.0));
    // Left-to-right for + and -
    assert!(approx_eq(evaluate_expression("10 - 3 - 2").unwrap(), 5.0));
}

/// Test that parentheses affect evaluation order correctly
#[test]
fn parentheses_affect_order() {
    assert!(approx_eq(evaluate_expression("(2 + 3) * 4").unwrap(), 20.0));
    assert!(approx_eq(
        evaluate_expression("((1 + 2) * (3 + 1))").unwrap(),
        12.0
    ));
}

/// Test variable assignment and usage in expressions
#[test]
fn assignment_and_variable_usage() {
    let mut ev = Evaluator::new();
    let v = ev.evaluate("x = 5").expect("assignment failed");
    assert!(approx_eq(v, 5.0));
    let v2 = ev.evaluate("x * 3").expect("use variable failed");
    assert!(approx_eq(v2, 15.0));
    ev.evaluate("x = 2 + 1").unwrap();
    assert!(approx_eq(ev.evaluate("x * 2").unwrap(), 6.0));
}

/// Test that referencing unknown variables produces an error
#[test]
fn unknown_variable_errors() {
    let mut ev = Evaluator::new();
    let res = ev.evaluate("nope + 1");
    assert!(res.is_err());
    let err = res.unwrap_err();
    assert!(err.contains("Unknown variable"));
}

/// Test that mismatched parentheses produce an error
#[test]
fn mismatched_parentheses_error() {
    let res = evaluate_expression("1 + (2 * 3");
    assert!(res.is_err());
    let msg = res.unwrap_err();
    assert!(msg.to_lowercase().contains("mismatched"));
}

/// Test division by zero behavior
#[test]
fn division_by_zero_behavior() {
    let v = evaluate_expression("1 / 0").expect("division returned Err unexpectedly");
    assert!(v.is_infinite());
}

/// Test evaluation of a more complex expression
#[test]
fn complex_expression() {
    let expr = "3 + 4 * 2 / ( 1 - 5 )";
    let val = evaluate_expression(expr).expect("complex expression failed");
    let expected = 3.0 + 4.0 * 2.0 / (1.0 - 5.0);
    assert!(approx_eq(val, expected));
}

/// Test that whitespace does not affect tokenization
#[test]
fn whitespace_and_tokenization() {
    let toks = tokenize("   x  =   12   +   3 ").unwrap();
    assert!(matches!(toks[0], Token::Ident(ref s) if s == "x"));
    assert!(matches!(toks[1], Token::Op('=')));
}

/// Test that invalid assignment syntax produces an error
#[test]
fn invalid_assignment_syntax() {
    let mut ev = Evaluator::new();
    let r = ev.evaluate("1 = 2");
    assert!(r.is_err());
}

/// Test exponentiation and right-associativity
#[test]
fn test_exponentiation() {
    assert!(approx_eq(evaluate_expression("2 ^ 3").unwrap(), 8.0));
    assert!(approx_eq(evaluate_expression("2 ^ 3 ^ 2").unwrap(), 512.0));
}

/// Test modulo operator
#[test]
fn test_modulo() {
    assert!(approx_eq(evaluate_expression("10 % 3").unwrap(), 1.0));
    assert!(approx_eq(evaluate_expression("20 % 5").unwrap(), 0.0));
}

/// Test unary operators (+/-)
#[test]
fn test_unary_operators() {
    assert!(approx_eq(evaluate_expression("-5").unwrap(), -5.0));
    assert!(approx_eq(evaluate_expression("+7").unwrap(), 7.0));
    assert!(approx_eq(evaluate_expression("-(3 + 2)").unwrap(), -5.0));
    assert!(approx_eq(evaluate_expression("-2 ^ 3").unwrap(), -8.0));
}

/// Test built-in mathematical functions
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
