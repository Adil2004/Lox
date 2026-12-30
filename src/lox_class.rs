use std::collections::HashMap;
use std::rc::Rc;

use crate::interpreter::*;
use crate::tokens::*;
use crate::error::*;
use crate::lox_callable::*;
use crate::lox_instance::*;
use crate::lox_function::*;


#[derive(Debug, Clone)]
pub struct LoxClass {
    name: String,
    superclass: Option<Rc<LoxClass>>,
    methods: HashMap<String, LoxFunction>,
}

impl LoxClass {
    pub fn new(name: String, superclass: Option<Rc<LoxClass>>, methods: HashMap<String, LoxFunction>) -> Self {
        Self {
            name,
            superclass,
            methods,
            
        }
    }

    pub fn find_method(&self, name: String) -> Option<LoxFunction> {
        if let Some(methods) = self.methods.get(&name) {
            Some(methods.clone())
        } else if let Some(superclass_new) = &self.superclass {
            return superclass_new.find_method(name);
        } else {
            None
        }
    }
}

impl LoxCallable for LoxClass {
    fn call(&self, interpreter: &Interpreter, arguments: Vec<Object>) -> Result<Object, LoxError> {
        let instance = LoxInstance::new(self.clone().into());
        let initializer = self.find_method("init".to_string());
        if let Some(value) = initializer {
            value.bind(&instance.clone()).unwrap().call(interpreter, arguments)?;
        }
        return Ok(Object::LoxInstance(instance.into()));
    }

    fn arity(&self) -> usize {
        if let Some(init) = self.find_method("init".to_string()) {
            return init.arity();
        } else {
            return 0;
        }
    }

    fn to_string_function(&self) -> String {
        todo!()
    }
}

impl std::fmt::Display for LoxClass {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name)
    }
}