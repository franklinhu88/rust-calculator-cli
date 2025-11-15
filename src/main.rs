use clap::Parser;

use rustycalc::{evaluate_expression, repl::run_repl};

#[derive(Parser)]
struct Args {
    /// Optional expression to evaluate non-interactively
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