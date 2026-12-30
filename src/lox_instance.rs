use std::cell::RefCell;
use std::collections::HashMap;

use crate::tokens::*;
use crate::error::*;
use crate::lox_class::*;


#[derive(Debug, Clone)]
pub struct LoxInstance {
    klass: RefCell<LoxClass>,
    fields: RefCell<HashMap<String, Object>>,
}

impl LoxInstance {
    pub fn new(klass: RefCell<LoxClass>) -> Self {
        Self {
            klass,
            fields : HashMap::new().into(),
        }
    }

    pub fn get(&self, name: Token, this: &LoxInstance) -> Result<Object, LoxError> {
        if let Some(value) = self.fields.borrow().get(&name.lexeme) {
            return Ok(value.clone());
        }

        let method_example = self.klass.borrow().find_method(name.lexeme.clone());

        if let Some(method) = method_example.clone() {
            return Ok(Object::Func(method.bind(&this).unwrap().into()));
        }
        
        Err(LoxError::runtime_error(
            name.clone(),
            format!("Undefined property '{}'", name.lexeme),
        ))
    }


    pub fn set(&self, name: Token, value: Object) -> Result<(), LoxError> {
        self.fields.borrow_mut().insert(name.lexeme, value);
        Ok(())
    }
}

impl std::fmt::Display for LoxInstance {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} instance", self.klass.borrow())
    }
}