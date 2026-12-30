use std::rc::Rc;

use crate::interpreter::*;
use crate::tokens::*;
use crate::error::*;

#[derive(Clone)]
pub struct Callable {
    pub func: Rc<dyn LoxCallable>,
}
pub trait LoxCallable {
    fn call(&self, interpreter: &Interpreter, arguments: Vec<Object>) -> Result<Object, LoxError>;
    fn arity(&self) -> usize;
    fn to_string_function(&self) -> String;
}


impl LoxCallable for Callable {
    fn call(&self, interpreter: &Interpreter, arguments: Vec<Object>) -> Result<Object, LoxError> {
        self.func.call(interpreter, arguments)
    }

    fn arity(&self) -> usize {
        self.func.arity()
    }

    fn to_string_function(&self) -> String {
        self.func.to_string_function()
    }
    
}