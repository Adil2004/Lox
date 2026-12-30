use crate::resolver::Resolver;
use crate::scanner::*;
use crate::parser::*;
use crate::error::*;
use crate::interpreter::*;
use std::io;
use std::process::exit;
use std::io::BufRead;
use std::rc::Rc;

// Create a lox language
pub struct Lox {
    pub interpreter: Interpreter,
    pub had_error: bool,
    pub had_runtime_error: bool,
}

impl Lox {
    pub fn new() -> Lox {
        Lox {
            interpreter: Interpreter::new(),
            had_error: false,
            had_runtime_error: false,
        }
    }
    
    // Check if there are any error
    pub fn had_error(&self) -> bool { 
        if self.had_error == true {
            return true;
        }
        return false;
    }

    // If error occurs, changes the variable to true
    pub fn set_had_error(&mut self, value: bool) {
        self.had_error = value
    }

    // Check if there are any runtime error
    pub fn had_runtime_error(&self) -> bool {
        if self.had_runtime_error == true {
            return true;
        }
        return false;
    }

    // If error occurs, changes the variable to true
    pub fn set_had_runtime_error(&mut self, value: bool) {
        self.had_runtime_error = value
    }

    // Runs the interpreter and executes the code by line
    pub fn run(&self, source: String) -> Result<(), LoxError> {
        let mut scanner = Scanner::new(&source);
        let tokens = scanner.scan_tokens()?;
        let mut parser = Parser::new(tokens.to_vec());
        let statements = parser.parse()?;
    
        let resolver = Resolver::new(&self.interpreter);
        let s = Rc::new(statements.clone());
        resolver.resolve(&Rc::clone(&s))?;

        if self.interpreter.interpret(&statements) {
            Ok(())
        } else {
            Err(LoxError::error(0, "".to_string()))
        }
    }

    // Runs the interpreter and executes the code by file
    pub fn run_file(&self, path: &str) -> io::Result<()> {
        let buf = std::fs::read_to_string(path)?; 
        match self.run(buf) {
            Ok(_) => {},
            Err(_) => {
                if self.had_error() {
                    exit(65);
                } else if self.had_runtime_error() {
                    exit(70);
                }
            }
        }
        
        Ok(())
    }

    // Runs the interpreter and executes the code
    pub fn run_prompt(&mut self) {
        let stdin = io::stdin();
        println!("> ");
        for line in stdin.lock().lines() {
            if let Ok(line) = line {
                if line.is_empty() {
                    break;
                }
                match self.run(line) {
                    Ok(_) => {},
                    Err(_) => {
                        // m.report("".to_string());
                    }
                }
                self.set_had_error(false);
            } else {
                break;
            }
        }
    }
    

}
