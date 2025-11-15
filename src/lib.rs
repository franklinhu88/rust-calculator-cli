pub mod parser;
pub mod evaluator;
pub mod repl;

use evaluator::Evaluator;

pub fn evaluate_expression(expr: &str) -> Result<f64, String> {
    let mut eval = Evaluator::new();
    eval.evaluate(expr)
}

#[cfg(test)]
mod tests;
