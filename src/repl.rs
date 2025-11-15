use std::io::{self, Write};

use crate::evaluator::Evaluator;

pub fn run_repl() {
    let mut eval = Evaluator::new();

    loop {
        print!("rustycalc> ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let input = input.trim();

        match input {
            ":quit" => break,
            "" => continue,
            _ => match eval.evaluate(input) {
                Ok(value) => println!("{}", value),
                Err(e) => println!("Error: {}", e),
            },
        }
    }
}
