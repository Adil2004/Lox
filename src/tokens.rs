use std::cell::RefCell;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::rc::Rc;
use crate::lox_function::LoxFunction;
use crate::lox_instance::LoxInstance;
use crate::token_type::*;
use crate::lox_class::*;
use crate::native_function::*;
use crate::lox_list::*;

#[derive(Debug, Clone)]
pub enum Object {
    Num(f64),
    Str(String),
    Bool(bool),
    List(Rc<RefCell<LoxList>>),
    Func(Rc<LoxFunction>),
    LoxClass(LoxClass),
    LoxInstance(Rc<LoxInstance>),
    NativeFunction(Rc<NativeFunction>),
    Nil,
}

impl fmt::Display for Object {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Object::Num(x) => write!(f, "{x}"),
            Object::Str(x) => write!(f, "\"{x}\""),
            Object::Bool(x) => {
                        if *x {
                            write!(f, "true")
                        } else {
                            write!(f, "false")
                        }
                    }
            Object::Func(_) => write!(f, "<func>"),
            Object::LoxClass(x) => write!(f, "{x}"),
            Object::LoxInstance(x)=> write!(f, "{x}"),
            Object::NativeFunction(x) => write!(f, "{x}"),
            Object::Nil => write!(f, "nil"),
            Object::List(x) => write!(f, "<list> [{:?}]", x.borrow().values),
        }
    }
}

const EPSILON: f64 = 1e-9;
impl PartialEq for Object {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Object::Num(a), Object::Num(b)) => (a - b).abs() < EPSILON,
            (Object::Str(a), Object::Str(b)) => a == b,
            (Object::Bool(a), Object::Bool(b)) => a == b,
            (Object::Func(_), Object::Func(_)) => todo!(),
            (Object::LoxClass(_), Object::LoxClass(_)) => todo!(),
            (Object::LoxInstance(_), Object::LoxInstance(_)) => todo!(),
            (Object::Nil, Object::Nil) => true,
            _ => false,
        }
    }
}

impl Hash for Object {
    fn hash<H: Hasher>(&self, state: &mut H) {
        match self {
            Object::Num(n) => {
                        n.to_bits().hash(state);
                    }
            Object::Str(s) => s.hash(state),
            Object::Bool(b) => b.hash(state),
            Object::Func(_) => todo!(),
            Object::LoxClass(_) => todo!(),
            Object::Nil => ().hash(state),
            Object::LoxInstance(_) => todo!(),
            Object::NativeFunction(_) => todo!(),
            Object::List(_) => todo!(),
        }
    }
}
impl Eq for Object {}

#[derive(Debug, PartialEq, Clone, Eq, Hash)]
pub struct Token {
    pub token_type: TokenType,
    pub lexeme: String,
    pub literal: Option<Object>,
    pub line: usize,
}

impl Token {
    pub fn new(token_type: TokenType, lexeme: String, literal: Option<Object>, line: usize) -> Self {
        Token {
            token_type,
            lexeme,
            literal,
            line,
        }
    }

    pub fn copy_token(&self) -> Token {
        Token {
            token_type: self.token_type.clone(),
            lexeme: self.lexeme.to_string(),
            literal: self.literal.clone(),
            line: self.line,
        }
    }

    pub fn is(&self, ttype: TokenType) -> bool {
        self.token_type == ttype
    }

}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:?} {} {:?}", self.token_type, self.lexeme, self.literal)
    }
}
