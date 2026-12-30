mod scanner;
mod error;
mod tokens;
mod token_type;
mod expr;
mod stmt;
mod runtime_error;
mod environment;
mod lox_callable;
mod resolver;
mod native_function;
mod parser;
mod lox;
mod interpreter;
mod lox_class;
mod lox_instance;
mod lox_function;
mod lox_list;
use std::env::{self};
use lox::*;
use std::process::exit;

// To run the Lox program
fn main() {
    let args: Vec<String> = env::args().collect();
    let mut lox = Lox::new();

    if args.len() > 2 {
        println!("Usage: lox [script]");
        exit(64);
    } else if args.len() == 2 {
        lox.run_file(&args[1]).expect("Could not run file");
    } else { 
        lox.run_prompt();
    }
}
