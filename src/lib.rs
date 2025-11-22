//! Top-level library entry point for the expression evaluation crate.
//!
//! This module defines the public interface for evaluating mathematical
//! expressions. It re-exports the core components of the system:
//! - The **parser**, which converts raw text into tokens and parse trees.
//! - The **evaluator**, which executes parsed expressions and computes results.
//! - The **REPL**, which provides an interactive interface for users.
//!
//! The primary function exported here, [`evaluate_expression`], provides a
//! convenient one-shot way to parse and compute the value of an expression.

pub mod evaluator;
pub mod parser;
pub mod repl;

use evaluator::Evaluator;

/// Evaluate a mathematical expression given as a string.
///
/// This function is the high-level entry point for consumers of the crate.
/// It creates a fresh [`Evaluator`] instance, parses the input expression,
/// executes it, and returns the resulting numeric value.
///
/// # Arguments
/// * `expr` - A string slice containing the expression to evaluate.
///
/// # Returns
/// * `Ok(f64)` — the numerical result of the expression.
/// * `Err(String)` — an error message if parsing or evaluation fails.
pub fn evaluate_expression(expr: &str) -> Result<f64, String> {
    let mut eval = Evaluator::new();
    eval.evaluate(expr)
}

#[cfg(test)]
mod tests;
