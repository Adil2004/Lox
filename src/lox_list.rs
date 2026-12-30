use crate::error::*;
use crate::tokens::*;

#[derive(Debug, Clone)]
// Create a List with name, and values as elements
pub struct LoxList {
    pub method_name: String,
    pub values: Vec<Object>,
}

// List functions
impl LoxList {
    pub fn new(method_name: String, values: Vec<Object>) -> Self {
        Self {
            method_name,
            values,
        }
    }

    // Add elements to list, when user initiliases list
    pub fn push(&mut self, value: Object) -> Result<LoxList, LoxError> {
        self.values.push(value);
        return Ok(self.clone());
    }

    // Remove the top element of the list
    pub fn pop(&mut self) -> Result<LoxList, LoxError> {
        self.values.remove(
            self.values.len()-1);
        return Ok(self.clone());
    }

    // Set the method name to a user called method 
    pub fn set_method_name(&mut self, method_name: String) -> Result<(), LoxError> {
        self.method_name = method_name;
        return Ok(())
    }
}
