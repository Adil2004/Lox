use core::fmt;
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::lox_callable::*;
use crate::tokens::*;


pub struct NativeFunction {
    pub func: Rc<dyn LoxCallable>,
}


impl PartialEq for NativeFunction {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(
            Rc::as_ptr(&self.func) as *const (),
            Rc::as_ptr(&other.func) as *const (),
        )
    }
}

impl fmt::Debug for NativeFunction {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "<Native-Function>")
    }
}

impl fmt::Display for NativeFunction {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "<Native-Function>")
    }
}


pub struct NativeClock;

impl LoxCallable for NativeClock {
    fn call(&self, _interpreter: &crate::interpreter::Interpreter, _arguments: Vec<crate::tokens::Object>) -> Result<crate::tokens::Object, crate::error::LoxError> {
        let start = SystemTime::now(); 
        let since_the_epoch = start.duration_since(UNIX_EPOCH) .expect("Negative Time"); 
        Ok(Object::Num(since_the_epoch.as_secs_f64() / 1000.0))
    }

    fn arity(&self) -> usize {
        return 0;
    }
    
    fn to_string_function(&self) -> String {
        "<native fn>".to_string()
    }
}