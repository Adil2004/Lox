use crate::token_type::*;
use crate::tokens::*;

#[derive(Debug)]
// Create a class of error to throw, instead of using throw in Java language
pub enum LoxError {
    ParseError { token: Token, message: String },
    RuntimeError { token: Token, message: String },
    Error { line: usize, message: String },
    ReturnValue { value: Object },
}

impl LoxError {
    // Report an error with line number and message used in Scanner
    pub fn error(line: usize, message: String) -> LoxError {
        let err = LoxError::Error{ line, message };
        // err.report("".to_string());
        err
    }

    // Report runtime error
    pub fn runtime_error(token: Token, message: String) -> LoxError {
        let err = LoxError::RuntimeError{ token: token.copy_token(), message,};
        // err.report("".to_string());
        err
    }

    // Report parsing error
    pub fn parse_error(token: Token, message: String) -> LoxError {
        let err = LoxError::ParseError{ token: token.copy_token(), message,};
        err.report("".to_string());
        err
    }

    // Report return error
    pub fn return_value(value: Object) -> LoxError {
        LoxError::ReturnValue { value }
    }

    // Report function
    pub fn report(&self, loc: String) {
        match self {
            LoxError::ParseError { token, message }
            | LoxError::RuntimeError { token, message } => {
                if token.is(TokenType::Eof) {
                    eprintln!("{} at end {}", token.line, message);
                } else {
                    eprintln!("line {} at '{}' {}", token.line, &token.lexeme, message);
                }
            }
            LoxError::Error { line, message } => {
                eprintln!("[line {}] Error{}: {}", line, loc, message);
            }
            LoxError::ReturnValue { .. } => {}
        };
    }
}