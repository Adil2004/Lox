use crate::expr::*;
use crate::lox_callable::*;
use crate::tokens::*;
use crate::token_type::*;
use crate::error::*;
use crate::stmt::*;
use crate::environment::*;
use crate::lox_function::*;
use crate::lox_class::*;
use crate::lox_instance::*;
use crate::native_function::*;
use crate::lox_list::*;

use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Deref;
use std::rc::Rc;

/*
Create an Interpreter class
@arg: environment, check if variable exist in environment 
@arg: locals, Local variables 
@arg: globals, Global variables
 */
pub struct Interpreter {
    environment: RefCell<Rc<RefCell<Environment>>>,
    locals: RefCell<HashMap<Expr, usize>>,
    globals: Rc<RefCell<Environment>>,
}

// Override statement methods for Interpreter
impl StmtVisitor<()> for Interpreter {
    fn visit_expression_stmt(&self, expr: &ExpressionStmt) -> Result<(), LoxError> {
        self.evaluate(&expr.expression)?;
        Ok(())
    }

    fn visit_print_stmt(&self, expr: &PrintStmt) -> Result<(), LoxError> {
        let value = self.evaluate(&expr.expression)?;
        println!("{}", self.stringify(Some(&value)));
        Ok(())
    }
    
    fn visit_var_stmt(&self, expr: &VarStmt) -> Result<(), LoxError> {
        let value = if let Some(initializer) = &expr.initializer {
            self.evaluate(&initializer)?
        } else {
            Object::Nil
        };

        self.environment.borrow().borrow_mut().define(expr.name.lexeme.clone(), value);
        Ok(())
    }
    
    fn visit_block_stmt(&self, expr: &BlockStmt) -> Result<(), LoxError> {
        let e = Environment::new_with_enclosing(self.environment.borrow().clone());
        self.execute_block(&expr.statements, e)
    }

    fn visit_if_stmt(&self, expr: &IfStmt) -> Result<(), LoxError> {
        if self.is_truthy(&self.evaluate(&expr.condition)?) {
            self.execute(&expr.then_branch)
        } else if let Some(else_branch) = &expr.else_branch {
            self.execute(else_branch)
        } else {
            Ok(())
        }
    }

    fn visit_while_stmt(&self, expr: &WhileStmt) -> Result<(), LoxError> {
        while self.is_truthy(&self.evaluate(&expr.condition)?) {
            self.execute(&expr.body)?;
        }
        Ok(())
    }
    
    fn visit_function_stmt(&self, expr: &FunctionStmt) -> Result<(), LoxError> {
        let function = LoxFunction::new(expr, 
            self.environment.borrow().deref(),
            false
        );
        self.environment.borrow().borrow_mut().define(
            expr.name.lexeme.clone(),
            Object::Func(
                Rc::new(function),
            ),
        );
        Ok(())
    }
    
    fn visit_return_stmt(&self, expr: &ReturnStmt) -> Result<(), LoxError> {
        if let Some(value) = &expr.value {
            Err(LoxError::return_value(self.evaluate(value)?))
        } else {
            Err(LoxError::return_value(Object::Nil))
        }
    }
    
    fn visit_asserttrue_stmt(&self, stmt: &AssertTrueStmt) -> Result<(), LoxError> {
        if self.is_truthy(&self.evaluate(&stmt.condition)?) {
            println!("True");
            Ok(())
        } else {
            println!("False");
            Ok(())
        }
    }
    
    fn visit_assertfalse_stmt(&self, stmt: &AssertFalseStmt) -> Result<(), LoxError> {
        if !self.is_truthy(&self.evaluate(&stmt.condition)?) {
            println!("True");
            Ok(())
        } else {
            println!("False");
            Ok(())
        }
    }
    
    fn visit_assertequals_stmt(&self, expr: &AssertEqualsStmt) -> Result<(), LoxError> {
        let mut left_value = Object::Nil;
        let mut right_value = Object::Nil;
        expr.expression.iter().try_for_each(|statement| {
            match self.evaluate(statement) {
                Ok(value) => {
                    if left_value == Object::Nil {
                        left_value = value.clone();
                    } else {
                        right_value = value.clone();
                    };
                    Ok(())
                }
                Err(e) => Err(e),
            }
        })?;

        if self.is_equal(&Some(left_value.clone()), &Some(right_value.clone())) {
            println!("Expected result: {}; Real result: {}; Pass", left_value.clone(), right_value.clone());
        } else {
            println!("Expected result: {}; Real result: {}; Fail", left_value.clone(), right_value.clone());
        }
        Ok(())
    }
    
    fn visit_class_stmt(&self, stmt: &ClassStmt) -> Result<(), LoxError> {
        let mut superclass: Option<LoxClass> = None;
        
        if let Some(c) = &stmt.superclass {
            let a = Some(
                self.evaluate(&Expr::Variable(c.clone()))?);
            if let Some(Object::LoxClass(d)) = a {
                superclass = Some(d.into());
            } else {
                return Err(LoxError::runtime_error(
                    stmt.superclass.clone().unwrap().name, 
                    "Superclass must be a class".to_string()));
            }
        }

        self.environment.borrow().borrow_mut().define(stmt.name.lexeme.clone(), Object::Nil);
        
        let mut enclosing = None;
        if let Some(ref s) = superclass {
            let mut e = Environment::new_with_enclosing(self.environment.borrow().clone());
            e.define("super".to_string(), Object::LoxClass(s.clone()));
            enclosing = Some(self.environment.replace(Rc::new(RefCell::new(e))));
        }

        if let Some(ref new) = superclass.clone() {
            self.environment.borrow().replace(
                            Environment::new_with_enclosing(
                            self.environment.borrow().clone()));
            self.environment.borrow().borrow_mut().define(
                "super".to_string(), Object::LoxClass(new.clone())
            )
        }
        

        let mut methods = HashMap::new();
        for method in stmt.methods.clone() {
            let function = LoxFunction::new(
                &method, &self.environment.borrow(),
            method.name.lexeme == "init".to_string());
            methods.insert(method.name.lexeme, function);
        }

        let klass = match superclass.clone() {
            Some(s) => LoxClass::new(stmt.name.lexeme.clone(), Some(Rc::new(s)), methods),
            None => LoxClass::new(stmt.name.lexeme.clone(), None, methods),
        };

        if let Some(previous) = enclosing {
            self.environment.replace(previous);
        }

        self.environment.borrow().borrow_mut().assign(&stmt.name, Object::LoxClass(klass))?;
        Ok(())
    
    }

}


// Override expression methods for Interpreter
impl ExprVisitor<Object> for Interpreter {
    fn visit_literal_expr(&self, expr: &LiteralExpr) -> Result<Object, LoxError>{
        Ok(expr.value.clone().unwrap())
    }

    fn visit_grouping_expr(&self, expr: &GroupingExpr) -> Result<Object, LoxError>{
       Ok(self.evaluate(&expr.expression)?)
    }

    fn visit_unary_expr(&self, expr: &UnaryExpr) -> Result<Object, LoxError> {
        let right = self.evaluate(&expr.right)?;

        match expr.operator.token_type {
            TokenType::Minus => match right {
                Object::Num(n) => return Ok(Object::Num(-n)),
                _ => return Ok(Object::Nil),
            },
            TokenType::Bang => {
                if self.is_truthy(&right) {
                    Ok(Object::Bool(false)) 
                } else {
                    Ok(Object::Bool(false))
                }
            }
            _ => Err(LoxError::error(
                0, 
                "Unreachable according to Nystron".to_string(),
            )),
        }
        
    }
    
    fn visit_binary_expr(&self, expr: &BinaryExpr) -> Result<Object, LoxError> {
        let left = self.evaluate(&expr.left)?;
        let right = self.evaluate(&expr.right)?;
        
        match expr.operator.token_type {
            TokenType::Minus => {
                if let Object::Num(left) = left {
                    if let Object::Num(right) = right {
                        return Ok(Object::Num(left - right));
                    }
                }
                return Err(LoxError::runtime_error(expr.operator.clone(), "Operand must be a number".to_string()));
            },
            TokenType::Slash => {
                if let Object::Num(left) = left {
                    if let Object::Num(right) = right {
                        return Ok(Object::Num(left / right));
                    }
                }
                return Err(LoxError::runtime_error(expr.operator.clone(), "Operand must be a number".to_string()));
            },
            TokenType::Star => {
                if let Object::Num(left) = left {
                    if let Object::Num(right) = right {
                        return Ok(Object::Num(left * right));
                    }
                }
                return Err(LoxError::runtime_error(expr.operator.clone(), "Operand must be a number".to_string()));
            },
            TokenType::Plus => {
                if let Object::Num(left) = left {
                    if let Object::Num(right) = right {
                        return Ok(Object::Num(left + right));
                    }
                }
                if let Object::Str(left) = left {
                    if let Object::Str(right) = right {
                        return Ok(Object::Str(format!("{}{}", left, right)));
                    }
                }
                return Err(LoxError::runtime_error(expr.operator.clone(), "Operands must be two numbers or two strings.".to_string()));
            },
            TokenType::Greater => {
                if let Object::Num(left) = left {
                    if let Object::Num(right) = right {
                        return Ok(Object::Bool(left > right));
                    }
                }
                return Err(LoxError::runtime_error(expr.operator.clone(), "Operand must be a number".to_string()));
            },
            TokenType::GreaterEqual => {
                if let Object::Num(left) = left {
                    if let Object::Num(right) = right {
                        return Ok(Object::Bool(left >= right));
                    }
                }
                return Err(LoxError::runtime_error(expr.operator.clone(), "Operand must be a number".to_string()));
            },
            TokenType::Less => {
                if let Object::Num(left) = left {
                    if let Object::Num(right) = right {
                        return Ok(Object::Bool(left < right));
                    }
                }
                return Err(LoxError::runtime_error(expr.operator.clone(), "Operand must be a number".to_string()));
            },
            TokenType::LessEqual => {
                if let Object::Num(left) = left {
                    if let Object::Num(right) = right {
                        return Ok(Object::Bool(left <= right));
                    }
                }
                return Err(LoxError::runtime_error(expr.operator.clone(), "Operand must be a number".to_string()));
            },
            TokenType::BangEqual => {
                return Ok(Object::Bool(!self.is_equal(&Some(left), &Some(right))));
            },
            TokenType::EqualEqual => {
                if let Object::Num(left) = left {
                    if let Object::Num(right) = right {
                        return Ok(Object::Bool(left == right));
                    }
                }
                return Err(LoxError::error(expr.operator.line, "Invalid expression".to_string()));
            },
            _ => Err(LoxError::error(expr.operator.line, "Not implemented yet".to_string()))
        }
        
    }
    
    fn visit_variable_expr(&self, expr: &VariableExpr) -> Result<Object, LoxError> {
        return self.look_up_variable(expr.name.clone(), Expr::Variable(expr.clone()));
    }
    
    fn visit_assign_expr(&self, expr: &AssignExpr) -> Result<Object, LoxError> {
        let value = self.evaluate(&expr.value)?;
        self.environment.borrow().borrow_mut().assign(&expr.name.clone(), value.clone())?;
        if let Some(distance) = self.locals.borrow().get(&Expr::Assign(expr.clone())) {
            self.environment.borrow().borrow_mut().assign_at(
                *distance,
                &expr.name,
                value.clone(),
            )?;
        } else {
            self.globals
                .borrow_mut()
                .assign(&expr.name, value.clone())?;
        }
        Ok(value)
    }

    fn visit_logical_expr(&self, expr: &LogicalExpr) -> Result<Object, LoxError> {
        let left = self.evaluate(&expr.left)?;

        if expr.operator.token_type == TokenType::Or {
            if self.is_truthy(&left) {
                return Ok(left);
            }
        } else if !self.is_truthy(&left) {
            return Ok(left);
        }

        self.evaluate(&expr.right)
    }

    fn visit_call_expr(&self, expr: &CallExpr) -> Result<Object, LoxError> {
        let callee = self.evaluate(&expr.callee)?;

        let mut arguments = Vec::new();
        for argument in &expr.arguments {
            arguments.push(self.evaluate(argument)?);
        }
        
        if let Object::Func(function) = callee {
            if arguments.len() != function.arity() {
                return Err(LoxError::runtime_error(
                    expr.paren.clone(), 
                    format!("Expected {} arguments but got {}.", 
                    function.arity(), 
                    arguments.len())));
            }
            function.call(self, arguments)
        } else if let Object::NativeFunction(klass) = callee {
            let func = &*klass.func;
            func.call(self, arguments)
        } else if let Object::List(lox_list) = callee { // Check if user calls method for list
            let mut lox_mut_list = lox_list.borrow_mut(); // Change the original list
            if arguments.len() == 0 { // If no arguments, assume that user calls pop() method on list
                if lox_mut_list.values.len() == 0 { // If no elements in the list, return error
                    return Err(LoxError::runtime_error(
                        expr.paren.clone(),
                        "Can not pop from empty list.".to_string(),
                    ));
                }
                lox_mut_list.pop()?;
                return Ok(Object::List(lox_list.clone())); // return original list with pop() method called
            }
            for argument in &expr.arguments {
                lox_mut_list.push(self.evaluate(argument)?)?; // push the element into original list
            }
            Ok(Object::List(lox_list.clone())) // return original list with push() method called
        } else if let Object::LoxClass(klass) = callee {
            if arguments.len() != klass.arity() {
                return Err(LoxError::runtime_error(
                    expr.paren.clone(),
                    format!(
                        "Expected {} arguments but got {}.",
                        klass.arity(),
                        arguments.len()
                    ),
                ));
            }
            Ok(Object::LoxInstance(LoxInstance::new(klass.into()).into()))
        } else {
            Err(LoxError::runtime_error(
                expr.paren.clone(),
                "Can only call functions and classes".to_string(),
            ))
        }
    }
    
    
    fn visit_get_expr(&self, expr: &GetExpr) -> Result<Object, LoxError> {
        let object = self.evaluate(&expr.object)?;
        if let Object::LoxInstance(instance) = object {
            return instance.get(expr.name.clone(), &instance.clone());
        }
        
        if let Object::List(list) = object {
            match expr.name.lexeme.as_str() {
                "length" => return Ok(Object::Num(list.borrow().values.len() as f64)), // return length of the list
                "push" => return Ok(Object::List(list)), // return list
                "pop" => return Ok(Object::List(list)), // return list
                _ => return Err(LoxError::runtime_error(
                    expr.name.clone(), 
                    format!("List has no property '{}'.", expr.name.lexeme)
                )),
            }
        }
        
        Err(LoxError::runtime_error(expr.name.clone(), 
        "Only instances have properties.".to_string()))
    }
    
    fn visit_set_expr(&self, expr: &SetExpr) -> Result<Object, LoxError> {
        let object = self.evaluate(&expr.object)?;
        if let Object::LoxInstance(new_object) = object {
            let value = self.evaluate(&expr.value)?;
            new_object.set(expr.name.clone(), value.clone())?;
            return Ok(value);
        }

        Err(LoxError::runtime_error(
            expr.name.clone(), 
            "Only instances have fields".to_string())
        )
    }
    
    fn visit_this_expr(&self, expr: &ThisExpr) -> Result<Object, LoxError> {
        return self.look_up_variable(expr.keyword.clone(), Expr::This(expr.clone()));
    }
    
    fn visit_super_expr(&self, expr: &SuperExpr) -> Result<Object, LoxError> {
        let binding = self.locals.borrow();
        let distance = binding.get(&Expr::Super(expr.clone()));
        let superclass: LoxClass = 
            if let Some(a) = self.environment.borrow().borrow()
                .get_at(*distance.unwrap(), "super".to_string()).ok() {
                if let Object::LoxClass(supercl) = a {
                    supercl
                } else {
                    panic!("Unable");
                }
            } else {
                panic!("Unable to");
            };

        let object = self.environment.borrow()
                            .borrow().get_at(distance.unwrap() - 1,
                             "this".to_string()).ok().unwrap();

        if let Some(method) = superclass.find_method(expr.method.lexeme.clone()) {
            if let Some(func) = Some(method) {
                if let Object::LoxInstance(instance) = object {
                    Ok(Object::Func(Rc::new(func.bind(&instance.clone())?)))
                } else {
                    Err(LoxError::runtime_error(expr.method.clone(), 
                        format!("Undefined property '{}'. ", expr.method.lexeme)))
                }
            } else {
                Err(LoxError::runtime_error(expr.method.clone(), 
                    format!("Undefined property '{}'. ", expr.method.lexeme)))
            }
        } else {
            Err(LoxError::runtime_error(expr.method.clone(), 
                format!("Undefined property '{}'. ", expr.method.lexeme)))
        }
    }
    
    fn visit_list_expr(&self, expr: &ListExpr) -> Result<Object, LoxError> {
        let elements = expr.elements.clone();
        let list_object = Object::List(Rc::new(LoxList{method_name: expr.name.lexeme.clone(), values: elements.clone()}.into())); 
    
        self.environment.borrow().borrow_mut().define(expr.name.lexeme.clone(), list_object.clone());
        Ok(list_object)
    }
}

// Execute the Lox program
impl Interpreter {
    pub fn new() -> Self {
        let globals = Rc::new(RefCell::new(Environment::new()));
        globals
            .borrow_mut()
            .define("clock".to_string(), 
            Object::NativeFunction(Rc::new(NativeFunction { func: Rc::new(NativeClock) })));

        Interpreter { 
            environment: globals.clone().into(),
            locals: RefCell::new(HashMap::new()),
            globals : Rc::clone(&globals),
        }
    }

    pub fn interpret(&self, statements: &[Stmt]) -> bool {
        let mut had_error = false;
        for statement in statements {
            if let Err(e) = self.execute(statement) {
                e.report("".to_string());
                had_error = true;
                break
            }
        }
        had_error
    }

    fn execute(&self, stmt: &Stmt) -> Result<(), LoxError> {
        stmt.accept(self)
    }

    pub fn execute_block(&self, statements: &[Stmt], environment: Environment) -> Result<(), LoxError> {
        let previous = self.environment.replace(Rc::new(RefCell::new(environment)));

        let result = statements.iter().try_for_each(|statement| self.execute(statement));

        self.environment.replace(previous);

        result
    }

    pub fn stringify(&self, object: Option<&Object>) -> String {
        match object {
            Some(obj) => match obj {
                Object::Num(value) => {
                    let mut text = value.to_string();
                    if text.ends_with(".0") {
                        text.truncate(text.len() - 2);
                    }
                    text
                }
                _ => obj.to_string(),
            },
            None => "nil".to_string(),
        }
    }

    fn evaluate(&self, expr: &Expr) -> Result<Object, LoxError> {
        expr.accept(self)
    }

    fn is_truthy(&self, object: &Object) -> bool {
        if matches!(object, Object::Nil | Object::Bool(false)) {
            false
        } else {
            true
        }
    }
    fn is_equal(&self, a: &Option<Object>, b: &Option<Object>) -> bool {
        match (a, b) {
            (Some(a_obj), Some(b_obj)) => a_obj == b_obj,
            (None, None) => true,
            (_, None) | (None, _) => false,
        }
    }

    pub fn resolve(&self, expr: Expr, depth: usize) -> Result<(), LoxError> {
        self.locals.borrow_mut().insert(expr, depth);
        Ok(())
    }

    fn look_up_variable(&self, name: Token, expr: Expr) -> Result<Object, LoxError> {
        if let Some(distance) = self.locals.borrow().get(&expr) {
            return self.environment.borrow().borrow().get_at(*distance, name.lexeme);
        } else {
            return self.globals.borrow().get(&name);
        };
    }
}