[![Review Assignment Due Date](https://classroom.github.com/assets/deadline-readme-button-22041afd0340ce965d47ae6ef1cefeee28c7c493a6346c4f15d667ab976d596c.svg)](https://classroom.github.com/a/A2XMx1Wt)
# RustyCalc

## Description

## Description

**RustyCalc** is a command-line calculator application written in Rust that aims to provide fast, reliable, and user-friendly expression evaluation directly from the terminal. The goal of the project is to build a modular and well-structured calculator capable of handling standard arithmetic operations (addition, subtraction, multiplication, division) as well as parentheses for expression grouping. In addition to evaluating single expressions, RustyCalc will support variable assignments (e.g., `x = 5 * 2`) and referencing those variables in future calculations, creating a simple REPL-like workflow for users.

The project emphasizes code organization, testing, and idiomatic Rust design. It will be structured into separate modules for input handling, expression parsing, evaluation, and error management, with built-in unit tests to ensure correctness and maintainability.

RustyCalc will make use of at least one third-party crate to simplify parsing and command-line interface management. Specifically, the [`clap`](https://crates.io/crates/clap) crate will be used to handle command-line arguments and options, while [`pest`](https://crates.io/crates/pest) or [`nom`](https://crates.io/crates/nom) will be used for expression parsing. This combination will allow for robust input processing and flexible future expansion (e.g., support for functions or constants).


## Installation

TODO: how to compile and install your project. This can be a trivial `cargo` command, but you may provide additional setup instructions, if needed. The goal here is to make sure that the instructor can compile/install and setup your project.

## How to use

TODO: describe how to use you project after compilation, installation and setup. Show some example use-cases if these are relevant.
