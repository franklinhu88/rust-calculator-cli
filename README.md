[![Review Assignment Due Date](https://classroom.github.com/assets/deadline-readme-button-22041afd0340ce965d47ae6ef1cefeee28c7c493a6346c4f15d667ab976d596c.svg)](https://classroom.github.com/a/A2XMx1Wt)

# RustyCalc

## Description

**RustyCalc** is a command-line calculator application written in Rust that aims to provide fast, reliable, and user-friendly expression evaluation directly from the terminal. The goal of the project is to build a modular and well-structured calculator capable of handling standard arithmetic operations (addition, subtraction, multiplication, division) as well as parentheses for expression grouping. In addition to evaluating single expressions, RustyCalc supports variable assignments (e.g., `x = 5 * 2`) and referencing those variables in future calculations, creating a simple REPL-like workflow for users.

The project emphasizes code organization, testing, and idiomatic Rust design. It is structured into separate modules for input handling, expression parsing, evaluation, and error management, with built-in unit tests to ensure correctness and maintainability.

RustyCalc uses third-party crates to simplify parsing and command-line interface management. Specifically, the [`clap`](https://crates.io/crates/clap) crate is used to handle command-line arguments and options, while [`regex`](https://crates.io/crates/regex) is used for tokenizing mathematical expressions. This combination allows for robust input processing and flexible future expansion, including support for mathematical functions and constants.

## Installation

To compile and install RustyCalc, you need to have [Rust](https://www.rust-lang.org/tools/install) installed on your system. Then, from the project root directory, run:

```bash
cargo build --release
```

This will compile the project and create an executable in `target/release/rustycalc`.

Optionally, you can install it system-wide with:

```bash
cargo install --path .
```

## How to Use

### Command-Line Usage

You can evaluate a single expression directly from the command line using the `--expr` (or `-e`) flag:

```bash
cargo run -- --expr "2 + 3 * 4"
# Output: 14

cargo run -- -e "x = 5 + 2"
# Output: 7
```

This allows you to quickly calculate expressions without entering the interactive REPL

### Interactive REPL

Running `cargo run` without any flags launches an interactive REPL where you can evaluate multiple expressions and manage variables:

```bash
RustyCalc REPL
Type ':help' for a list of commands.

rustycalc> 2 + 3 * 4
14
rustycalc> x = 10
10
rustycalc> x * 2
20
rustycalc> :vars
Variables:
  x = 10
rustycalc> :quit
```

### REPL Commands

- `:help` — Display a list of available commands and usage instructions.
- `:vars` — List all currently defined variables and their values.
- `:quit` — Exit the REPL.

### Supported Operations and Functions

- Basic arithmetic: addition (`+`), subtraction (`-`), multiplication (`*`), division (`/`)
- Exponentiation (`^`) and modulo (`%`)
- Parentheses for grouping expressions
- Unary operators: positive (`+`) and negative (`-`)
- Built-in mathematical functions: `sin`, `cos`, `tan`, `sqrt`, `ln`, `log`, `exp`

### Example Expressions 
```bash
3 + 4 * 2
(1 + 2) * (3 + 4)
sqrt(16) + sin(3.1415 / 2)
x = 5
x ^ 2 + 10
```

This provides both a convenient one-off evaluation mode and a flexible interactive environment for more complex calculations.

