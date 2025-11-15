use std::io::{self, Write};
use crate::evaluator::Evaluator;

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
