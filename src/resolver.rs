use crate::interpreter::*;
use crate::expr::*;
use crate::tokens::*;
use crate::error::*;
use crate::stmt::*;

use std::cell::RefCell;
use std::collections::HashMap;


pub struct Resolver<'a> {
    interpreter: &'a Interpreter,
    scope: RefCell<Vec<HashMap<String, bool>>>,
    current_function: RefCell<FunctionType>,
    current_class: RefCell<ClassType>,
}

#[derive(PartialEq)]
enum FunctionType {
    None,
    Function,
    Initializer,
    Method,
}

#[derive(PartialEq)]
enum ClassType {
    None,
    Class,
    SubClass,
}

impl<'a> StmtVisitor<()> for Resolver<'a> {
    fn visit_block_stmt(&self, stmt: &BlockStmt) -> Result<(), LoxError> {
        self.begin_scope()?;
        self.resolve(&stmt.statements)?;
        self.end_scope()?;
        Ok(())
    }

    fn visit_expression_stmt(&self, stmt: &ExpressionStmt) -> Result<(), LoxError> {
        self.resolve_expr(&stmt.expression)?;
        Ok(())
    }

    fn visit_function_stmt(&self, stmt: &FunctionStmt) -> Result<(), LoxError> {
        self.declare(stmt.name.clone())?;
        self.define(stmt.name.clone())?;

        self.resolve_function(stmt, FunctionType::Function)?;
        Ok(())
    }

    fn visit_if_stmt(&self, stmt: &IfStmt) -> Result<(), LoxError> {
        self.resolve_expr(&stmt.condition)?;
        self.resolve_stmt(&stmt.then_branch.clone())?;
        if let Some(else_branch) = &stmt.else_branch.clone() {
            self.resolve_stmt(else_branch)?;
        }
        Ok(())
    }

    fn visit_print_stmt(&self, stmt: &PrintStmt) -> Result<(), LoxError> {
        self.resolve_expr(&stmt.expression)?;
        Ok(())
    }

    fn visit_return_stmt(&self, stmt: &ReturnStmt) -> Result<(), LoxError> {
        if *self.current_function.borrow() == FunctionType::None {
            LoxError::parse_error(stmt.keyword.clone(), "Can't return from top-level code.".to_string());
        }
        if let Some(value) = &stmt.value.clone() {
            if self.current_function == FunctionType::Initializer.into() {
                LoxError::parse_error(stmt.keyword.clone(), 
                "Can't return a value from an initializer".to_string());
            }
            self.resolve_expr(value)?;
        }
        Ok(())
    }

    fn visit_var_stmt(&self, stmt: &VarStmt) -> Result<(), LoxError> {
        self.declare(stmt.name.clone())?;
        if let Some(ref init) = stmt.initializer {
            self.resolve_expr(init)?;
        }
        self.define(stmt.name.clone())?;
        Ok(())
    }

    fn visit_while_stmt(&self, stmt: &WhileStmt) -> Result<(), LoxError> {
        self.resolve_expr(&stmt.condition)?;
        self.resolve_stmt(&stmt.body.clone())?;
        Ok(())
    }

    fn visit_asserttrue_stmt(&self, _stmt: &AssertTrueStmt) -> Result<(), LoxError> {
        Ok(())
    }

    fn visit_assertfalse_stmt(&self, _stmt: &AssertFalseStmt) -> Result<(), LoxError> {
        Ok(())
    }

    fn visit_assertequals_stmt(&self, _stmt: &AssertEqualsStmt) -> Result<(), LoxError> {
        Ok(())
    }
    
    fn visit_class_stmt(&self, stmt: &ClassStmt) -> Result<(), LoxError> {
        let enclosing_class = self.current_class.replace(ClassType::Class);

        self.declare(stmt.name.clone())?;
        self.define(stmt.name.clone())?;

        if let Some(superclass) = stmt.superclass.clone() {
            if stmt.name.lexeme == stmt.superclass.clone().unwrap().name.lexeme {
                return Err(LoxError::parse_error(
                    stmt.superclass.clone().unwrap().name, 
                    "A class can't interit from itself.".to_string()));
            }
            self.current_class.replace(ClassType::SubClass);
            self.resolve_expr(&Expr::Variable(
                superclass.clone()))?;
        }

        if let Some(_) = stmt.superclass.clone() {
            self.begin_scope()?;
            if let Some(last_scope) = 
                            self.scope.borrow_mut().last_mut() {
                last_scope.insert("super".to_string(), true);
            }
        }


        self.begin_scope()?;
        
        if let Some(last_scope) = self.scope.borrow_mut().last_mut() {
            last_scope.insert("this".to_string(), true);
        }

        for method in stmt.methods.clone() {
            let declaration = FunctionType::Method;

            if let Stmt::Function(method_new) = Stmt::Function(method) {
                self.resolve_function(&method_new, declaration)?;
            }
        }

        self.end_scope()?;

        if let Some(_) = stmt.superclass.clone() {
            self.end_scope()?;
        }

        self.current_class.replace(enclosing_class);

        Ok(())
    }
}

impl<'a> ExprVisitor<()> for Resolver<'a> {
    fn visit_assign_expr(&self, expr: &AssignExpr) -> Result<(), LoxError> {
        self.resolve_expr(&expr.value)?;
        self.resolve_local(&Expr::Assign(expr.clone()), expr.name.clone())?;
        Ok(())
    }

    fn visit_call_expr(&self, expr: &CallExpr) -> Result<(), LoxError> {
        self.resolve_expr(&expr.callee.clone())?;
        for argument in expr.arguments.iter() {
            self.resolve_expr(argument)?;
        }
        Ok(())
    }

    fn visit_binary_expr(&self, expr: &BinaryExpr) -> Result<(), LoxError> {
        self.resolve_expr(&expr.left)?;
        self.resolve_expr(&expr.right)?;
        Ok(())
    }

    fn visit_grouping_expr(&self, expr: &GroupingExpr) -> Result<(), LoxError> {
        self.resolve_expr(&expr.expression)?;
        Ok(())
    }

    fn visit_literal_expr(&self, _expr: &LiteralExpr) -> Result<(), LoxError> {
        Ok(())
    }

    fn visit_logical_expr(&self, expr: &LogicalExpr) -> Result<(), LoxError> {
        self.resolve_expr(&expr.left)?;
        self.resolve_expr(&expr.right)?;
        Ok(())
    }

    fn visit_unary_expr(&self, expr: &UnaryExpr) -> Result<(), LoxError> {
        self.resolve_expr(&expr.right)?;
        Ok(())
    }

    fn visit_variable_expr(&self, expr: &VariableExpr) -> Result<(), LoxError> {
        if !self.scope.borrow().is_empty() {
            if let Some(scope) = self.scope.borrow().last() {
                if let Some(false) = scope.get(&expr.name.lexeme) {
                    return Err(LoxError::runtime_error(expr.name.clone(), "Can't read local variable in its own initializer.".to_string()));
                }
            }
        }
        self.resolve_local(&Expr::Variable(expr.clone()), expr.name.clone())?;
        Ok(())
    }

    fn visit_get_expr(&self, expr: &GetExpr) -> Result<(), LoxError> {
        self.resolve_expr(&expr.object)?;
        Ok(())
    }
    
    fn visit_set_expr(&self, expr: &SetExpr) -> Result<(), LoxError> {
        self.resolve_expr(&expr.value)?;
        self.resolve_expr(&expr.object)?;
        Ok(())
    }

    fn visit_super_expr(&self, expr: &SuperExpr) -> Result<(), LoxError> {
        if *self.current_class.borrow() == ClassType::None {
            return Err(LoxError::parse_error(expr.keyword.clone(), 
                "Can't use 'super' outside of a class".to_string()));
        } else if *self.current_class.borrow() != ClassType::SubClass {
            return Err(LoxError::parse_error(expr.keyword.clone(), 
                "Can't use 'super' in a class with no superclass".to_string()));
        }
        self.resolve_local(&Expr::Super(expr.clone()), expr.keyword.clone())?;
        Ok(())
    }
    
    fn visit_this_expr(&self, expr: &ThisExpr) -> Result<(), LoxError> {
        if *self.current_class.borrow() == ClassType::None {
            LoxError::runtime_error(expr.keyword.clone(), 
            "Can't use 'this' outside of a class.".to_string());
        }
        self.resolve_local(&Expr::This(expr.clone()), expr.keyword.clone())?;
        Ok(())
    }
    
    fn visit_list_expr(&self, _: &ListExpr) -> Result<(), LoxError> {
        Ok(())
    }
    
}

// Define variable scope in the Lox program
impl<'a> Resolver<'a> {
    pub fn new(interpreter: &Interpreter) -> Resolver {
        Resolver { interpreter, 
            scope: Vec::new().into(), 
            current_function: RefCell::new(FunctionType::None),
            current_class: RefCell::new(ClassType::None),
        }
    }

    fn begin_scope(&self) -> Result<(), LoxError> {
        self.scope.borrow_mut().push(HashMap::new());
        Ok(())
    }

    pub fn resolve(&self, statements: &[Stmt]) -> Result<(), LoxError> {
        for statement in statements {
            self.resolve_stmt(statement)?;
        }
        Ok(())
    }

    fn resolve_function(&self, function: &FunctionStmt, type_function: FunctionType) -> Result<(), LoxError> {
        let enclosing_function = self.current_function.replace(type_function);
        
        self.begin_scope()?;

        for param in function.params.iter() {
            self.declare(param.clone())?;
            self.define(param.clone())?;
        }

        self.resolve(&function.body)?;
        self.end_scope()?;
        self.current_function.replace(enclosing_function);
        Ok(())
    }

    fn resolve_stmt(&self, stmt: &Stmt) -> Result<(), LoxError> {
        stmt.accept(self)?;
        Ok(())
    }

    fn resolve_expr(&self, expr: &Expr) -> Result<(), LoxError> {
        expr.accept(self)?;
        Ok(())
    }

    fn end_scope(&self) -> Result<(), LoxError>{
        self.scope.borrow_mut().pop();
        Ok(())
    }

    fn declare(&self, name: Token) -> Result<(), LoxError> {
        if self.scope.borrow().is_empty() {
            return Ok(());
        }
        
        let mut scopes = self.scope.borrow_mut();
        if let Some(scope) = scopes.last_mut() {
            if scope.contains_key(&name.lexeme) {
                return Err(LoxError::parse_error(name,  "Already a variable with this name in this scope.".to_string()));
            }
            scope.insert(name.lexeme.clone(), false);
        }
        Ok(())
    }

    fn define(&self, name: Token) -> Result<(), LoxError> {
        if self.scope.borrow().is_empty() {
            return Ok(());
        }
        let mut scopes = self.scope.borrow_mut();
        if let Some(scope) = scopes.last_mut() {
            scope.insert(name.lexeme.clone(), true);
        }
        Ok(())
    }

    fn resolve_local(&self, expr: &Expr, name: Token) -> Result<(), LoxError> {
        for (i, scope) in self.scope.borrow().iter().rev().enumerate() {
            if scope.contains_key(&name.lexeme) {
                self.interpreter.resolve(expr.clone(), i)?;
                return Ok(());
            }
        }
        Ok(())
    }
}