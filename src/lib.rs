pub mod parser;
pub mod evaluator;
pub mod repl;

use evaluator::Evaluator;

/// Evaluate a single expression (used by CLI mode)
pub fn evaluate_expression(expr: &str) -> Result<f64, String> {
    let mut eval = Evaluator::new();
    eval.evaluate(expr)
}
