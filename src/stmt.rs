use crate::error::*;
use crate::expr::*;
use crate::tokens::*;
use std::rc::Rc;
#[derive(Debug, Clone, Eq, Hash, PartialEq)]

pub enum Stmt {
    Block(BlockStmt),
    Class(ClassStmt),
    Expression(ExpressionStmt),
    Function(FunctionStmt),
    If(IfStmt),
    Print(PrintStmt),
    Return(ReturnStmt),
    Var(VarStmt),
    While(WhileStmt),
    AssertTrue(AssertTrueStmt),
    AssertFalse(AssertFalseStmt),
    AssertEquals(AssertEqualsStmt),
}
impl Stmt {
    pub fn accept<T>(&self, stmt_visitor: &dyn StmtVisitor<T>) -> Result<T, LoxError> {
        match self {
            Stmt::Block(val) => val.accept(stmt_visitor),
            Stmt::Class(val) => val.accept(stmt_visitor),
            Stmt::Expression(val) => val.accept(stmt_visitor),
            Stmt::Function(val) => val.accept(stmt_visitor),
            Stmt::If(val) => val.accept(stmt_visitor),
            Stmt::Print(val) => val.accept(stmt_visitor),
            Stmt::Return(val) => val.accept(stmt_visitor),
            Stmt::Var(val) => val.accept(stmt_visitor),
            Stmt::While(val) => val.accept(stmt_visitor),
            Stmt::AssertTrue(val) => val.accept(stmt_visitor),
            Stmt::AssertFalse(val) => val.accept(stmt_visitor),
            Stmt::AssertEquals(val) => val.accept(stmt_visitor),
        }
    }
}

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub struct BlockStmt {
    pub statements: Vec<Stmt>,
}

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub struct ClassStmt {
    pub name: Token,
    pub superclass: Option<VariableExpr>,
    pub methods: Vec<FunctionStmt>,
}

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub struct ExpressionStmt {
    pub expression: Expr,
}

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub struct FunctionStmt {
    pub name: Token,
    pub params: Rc<Vec<Token>>,
    pub body: Rc<Vec<Stmt>>,
}

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub struct IfStmt {
    pub condition: Expr,
    pub then_branch: Box<Stmt>,
    pub else_branch: Option<Box<Stmt>>,
}

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub struct PrintStmt {
    pub expression: Expr,
}

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub struct ReturnStmt {
    pub keyword: Token,
    pub value: Option<Expr>,
}

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub struct VarStmt {
    pub name: Token,
    pub initializer: Option<Expr>,
}

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub struct WhileStmt {
    pub condition: Expr,
    pub body: Box<Stmt>,
}

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub struct AssertTrueStmt {
    pub condition: Expr,
}

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub struct AssertFalseStmt {
    pub condition: Expr,
}

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub struct AssertEqualsStmt {
    pub expression: Vec<Expr>,
}

pub trait StmtVisitor<T> {
    fn visit_block_stmt(&self, stmt: &BlockStmt) -> Result<T, LoxError>;
    fn visit_class_stmt(&self, stmt: &ClassStmt) -> Result<T, LoxError>;
    fn visit_expression_stmt(&self, stmt: &ExpressionStmt) -> Result<T, LoxError>;
    fn visit_function_stmt(&self, stmt: &FunctionStmt) -> Result<T, LoxError>;
    fn visit_if_stmt(&self, stmt: &IfStmt) -> Result<T, LoxError>;
    fn visit_print_stmt(&self, stmt: &PrintStmt) -> Result<T, LoxError>;
    fn visit_return_stmt(&self, stmt: &ReturnStmt) -> Result<T, LoxError>;
    fn visit_var_stmt(&self, stmt: &VarStmt) -> Result<T, LoxError>;
    fn visit_while_stmt(&self, stmt: &WhileStmt) -> Result<T, LoxError>;
    fn visit_asserttrue_stmt(&self, stmt: &AssertTrueStmt) -> Result<T, LoxError>;
    fn visit_assertfalse_stmt(&self, stmt: &AssertFalseStmt) -> Result<T, LoxError>;
    fn visit_assertequals_stmt(&self, stmt: &AssertEqualsStmt) -> Result<T, LoxError>;
}

impl BlockStmt {
    fn accept<T>(&self, visitor: &dyn StmtVisitor<T>) -> Result<T, LoxError> {
        visitor.visit_block_stmt(self)
    }
}

impl ClassStmt {
    fn accept<T>(&self, visitor: &dyn StmtVisitor<T>) -> Result<T, LoxError> {
        visitor.visit_class_stmt(self)
    }
}

impl ExpressionStmt {
    fn accept<T>(&self, visitor: &dyn StmtVisitor<T>) -> Result<T, LoxError> {
        visitor.visit_expression_stmt(self)
    }
}

impl FunctionStmt {
    fn accept<T>(&self, visitor: &dyn StmtVisitor<T>) -> Result<T, LoxError> {
        visitor.visit_function_stmt(self)
    }
}

impl IfStmt {
    fn accept<T>(&self, visitor: &dyn StmtVisitor<T>) -> Result<T, LoxError> {
        visitor.visit_if_stmt(self)
    }
}

impl PrintStmt {
    fn accept<T>(&self, visitor: &dyn StmtVisitor<T>) -> Result<T, LoxError> {
        visitor.visit_print_stmt(self)
    }
}

impl ReturnStmt {
    fn accept<T>(&self, visitor: &dyn StmtVisitor<T>) -> Result<T, LoxError> {
        visitor.visit_return_stmt(self)
    }
}

impl VarStmt {
    fn accept<T>(&self, visitor: &dyn StmtVisitor<T>) -> Result<T, LoxError> {
        visitor.visit_var_stmt(self)
    }
}

impl WhileStmt {
    fn accept<T>(&self, visitor: &dyn StmtVisitor<T>) -> Result<T, LoxError> {
        visitor.visit_while_stmt(self)
    }
}

impl AssertTrueStmt {
    fn accept<T>(&self, visitor: &dyn StmtVisitor<T>) -> Result<T, LoxError> {
        visitor.visit_asserttrue_stmt(self)
    }
}

impl AssertFalseStmt {
    fn accept<T>(&self, visitor: &dyn StmtVisitor<T>) -> Result<T, LoxError> {
        visitor.visit_assertfalse_stmt(self)
    }
}

impl AssertEqualsStmt {
    fn accept<T>(&self, visitor: &dyn StmtVisitor<T>) -> Result<T, LoxError> {
        visitor.visit_assertequals_stmt(self)
    }
}

