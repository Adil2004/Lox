use std::borrow::BorrowMut;
use std::cell::RefCell;
use std::rc::Rc;

use crate::environment::*;
use crate::interpreter::*;
use crate::lox_instance::*;
use crate::stmt::*;
use crate::tokens::*;
use crate::error::*;
use crate::lox_callable::*;


#[derive(Debug, Clone)]
pub struct LoxFunction {
    name: Token,
    params: Rc<Vec<Token>>,
    body: Rc<Vec<Stmt>>,
    is_initializer: bool,
    closure: Rc<RefCell<Environment>>,
}

impl LoxFunction {
    pub fn new(declaration: &FunctionStmt, closure: &Rc<RefCell<Environment>>,
                is_initializer: bool) -> Self {
        Self {
            name: declaration.name.clone(),
            params: Rc::clone(&declaration.params),
            body: Rc::clone(&declaration.body),
            is_initializer,
            closure: Rc::clone(&closure),
        }
    }
    
    pub fn bind(&self, instance: &LoxInstance) -> Result<LoxFunction, LoxError> {
        let mut environment = Environment::new_with_enclosing(self.closure.clone());
        environment.borrow_mut().define("this".to_string(), Object::LoxInstance(instance.clone().into()));
        Ok(LoxFunction { name: self.name.clone(), 
            params: self.params.clone(), 
            body: self.body.clone(), 
            is_initializer : self.is_initializer,
            closure: RefCell::new(environment).into(),
        })
    }
}

impl LoxCallable for LoxFunction {

    fn call(&self, interpreter: &Interpreter, arguments: Vec<Object>) -> Result<Object, LoxError> {
        let mut environment = Environment::new_with_enclosing(Rc::clone(&self.closure));

        for (i, param) in self.params.iter().enumerate() {
            environment.borrow_mut().define(param.lexeme.clone(), arguments[i].clone());
        }

        if self.is_initializer {
            return self.closure.borrow().get_at(0, "this".to_string());
        }

        match interpreter.execute_block(&self.body, environment) {
            Err(LoxError::ReturnValue { value }) => Ok(value),
            Err(e) => Err(e),
            Ok(_) => Ok(Object::Nil),
        }
    }

    fn arity(&self) -> usize {
        self.params.len()
    }

    fn to_string_function(&self) -> String {
        format!("<fn {}>", self.name.lexeme.clone())
    }
}
