//! Interactive Read-Eval-Print Loop (REPL) for RustyCalc.
//!
//! This module provides an interactive command-line environment in which
//! users can enter expressions, evaluate them, and inspect stored variables.
//! The REPL uses the [`Evaluator`] from the main library to maintain state
//! across user inputs, enabling persistent variables.
//!
//! Supported REPL commands:
//! - `:help` — Show available commands.
//! - `:vars` — List currently stored variables.
//! - `:quit` — Exit the REPL.
//!
//! Any other input is treated as a mathematical expression.

use crate::evaluator::Evaluator;
use std::io::{self, Write};

/// Run the RustyCalc interactive REPL.
///
/// The REPL prints a prompt (`rustycalc>`) and waits for user input.
/// It maintains a single [`Evaluator`] instance so that variable assignments
/// persist across multiple entered expressions.
///
/// Commands begin with a colon (`:`) and provide utility behaviors such as
/// showing help or printing the current variable table.
pub fn run_repl() {
    let mut eval = Evaluator::new();

    println!("RustyCalc REPL");
    println!("Type ':help' for a list of commands.\n");

    loop {
        print!("rustycalc> ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let input = input.trim();

        match input {
            ":quit" => break,

            ":help" => {
                println!("Available commands:");
                println!("  :help       Show this help message");
                println!("  :vars       List all stored variables");
                println!("  :quit       Exit the REPL");
                println!("You can also type any arithmetic expression to evaluate it.");
                continue;
            }

            ":vars" => {
                if eval.vars.is_empty() {
                    println!("(no variables defined)");
                } else {
                    println!("Variables:");
                    for (name, val) in &eval.vars {
                        println!("  {} = {}", name, val);
                    }
                }
                continue;
            }

            "" => continue,

            _ => match eval.evaluate(input) {
                Ok(value) => println!("{}", value),
                Err(e) => println!("Error: {}", e),
            },
        }
    }
}
