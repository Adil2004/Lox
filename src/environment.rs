use std::collections::HashMap;
use crate::tokens::*;
use crate::error::*;
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug, Clone)]
pub struct Environment {
    pub values: HashMap<String, Object>,
    pub enclosing: Option<Rc<RefCell<Environment>>>,
}

// Memory for variable values assigned to a name
impl Environment {
    pub fn new() -> Self {
        Environment {
            values: HashMap::new(),
            enclosing: None,
        }
    }

    pub fn new_with_enclosing(enclosing: Rc<RefCell<Environment>>) -> Environment {
        Environment {
            values: HashMap::new(),
            enclosing: Some(enclosing),
        }
    }

    pub fn define(&mut self, name: String, value: Object) {
        self.values.insert(name, value);
    }

    pub fn get(&self, name: &Token) -> Result<Object, LoxError> {
        if let Some(value) = self.values.get(&name.lexeme) {
            Ok(value.clone())
        } else if let Some(enclosing) = &self.enclosing {
            enclosing.borrow().get(name)
        } else {
            Err(LoxError::runtime_error(
                name.clone(), 
                format!("Undefined variable '{}'.", &name.lexeme),
            ))
        }
    }

    pub fn assign(&mut self, name: &Token, value: Object) -> Result<(), LoxError> {
        if self.values.contains_key(&name.lexeme) {
            self.values.insert(name.lexeme.clone(), value);
            Ok(())
        } else if let Some(enclosing) = &self.enclosing {
            enclosing.borrow_mut().assign(name, value)
        } else {
            Err(LoxError::runtime_error(
                name.clone(),
                format!("Undefined variable '{}'.", name.to_string()),
            ))
        }
    }

    pub fn get_at(&self, distance: usize, name: String) -> Result<Object, LoxError> {
        if distance == 0 {
            Ok(self.values.get(&name).unwrap().clone())
        } else {
            self.enclosing
                .as_ref()
                .unwrap()
                .borrow()
                .get_at(distance - 1, name)
        }
    }

    pub fn assign_at(&mut self, distance: usize, name: &Token, value: Object) -> Result<(), LoxError> {
        self.ancestor(distance).unwrap().values.insert(name.lexeme.clone(), value);
        Ok(())
    }

    pub fn ancestor(&self, distance: usize) -> Result<Environment, LoxError> {
        let mut enviro = self.clone();
        let mut count = 0;
        while count < distance {
            enviro = enviro.enclosing.clone().unwrap().borrow().clone();
            count += 1;
        }
        return Ok(enviro.clone());
    }
}
