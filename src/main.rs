//! Binary entry point for the RustyCalc application.
//!
//! This file defines the command-line interface (CLI) for RustyCalc using
//! the [`clap`] crate. Users may evaluate a single expression directly via
//! a command-line flag or enter an interactive Read-Eval-Print Loop (REPL).
//!
//! # Overview
//! - If `--expr <expression>` is provided, the program evaluates the
//!   expression once and prints the result.
//! - If no expression is provided, the interactive REPL is launched.
//!
//! The REPL supports multi-step interaction and is implemented in the
//! `repl` module of the RustyCalc library.

use clap::Parser;
use rustycalc::{evaluate_expression, repl::run_repl};

/// Command-line arguments for the RustyCalc binary.
#[derive(Parser)]
struct Args {
    /// Optional inline expression to evaluate.
    ///
    /// If provided, RustyCalc will compute the value of this expression
    /// and exit immediately.
    #[arg(short, long)]
    expr: Option<String>,
}

fn main() {
    let args = Args::parse();

    if let Some(expr) = args.expr {
        match evaluate_expression(&expr) {
            Ok(value) => println!("{}", value),
            Err(e) => eprintln!("Error: {}", e),
        }
    } else {
        println!("Starting RustyCalc REPL. Type ':quit' to exit.");
        run_repl();
    }
}
