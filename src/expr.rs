use crate::error::*;
use crate::tokens::*;
use std::rc::Rc;
#[derive(Debug, Clone, Eq, Hash, PartialEq)]

pub enum Expr {
    Assign(AssignExpr),
    Call(CallExpr),
    Get(GetExpr),
    Binary(BinaryExpr),
    Grouping(GroupingExpr),
    Literal(LiteralExpr),
    Set(SetExpr),
    Super(SuperExpr),
    This(ThisExpr),
    Logical(LogicalExpr),
    Unary(UnaryExpr),
    Variable(VariableExpr),
    List(ListExpr),
}
impl Expr {
    pub fn accept<T>(&self, expr_visitor: &dyn ExprVisitor<T>) -> Result<T, LoxError> {
        match self {
            Expr::Assign(val) => val.accept(expr_visitor),
            Expr::Call(val) => val.accept(expr_visitor),
            Expr::Get(val) => val.accept(expr_visitor),
            Expr::Binary(val) => val.accept(expr_visitor),
            Expr::Grouping(val) => val.accept(expr_visitor),
            Expr::Literal(val) => val.accept(expr_visitor),
            Expr::Set(val) => val.accept(expr_visitor),
            Expr::Super(val) => val.accept(expr_visitor),
            Expr::This(val) => val.accept(expr_visitor),
            Expr::Logical(val) => val.accept(expr_visitor),
            Expr::Unary(val) => val.accept(expr_visitor),
            Expr::Variable(val) => val.accept(expr_visitor),
            Expr::List(val) => val.accept(expr_visitor),
        }
    }
}

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub struct AssignExpr {
    pub name: Token,
    pub value: Box<Expr>,
}

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub struct CallExpr {
    pub callee: Rc<Expr>,
    pub paren: Token,
    pub arguments: Vec<Expr>,
}

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub struct GetExpr {
    pub object: Box<Expr>,
    pub name: Token,
}

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub struct BinaryExpr {
    pub left: Box<Expr>,
    pub operator: Token,
    pub right: Box<Expr>,
}

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub struct GroupingExpr {
    pub expression: Box<Expr>,
}

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub struct LiteralExpr {
    pub value: Option<Object>,
}

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub struct SetExpr {
    pub object: Box<Expr>,
    pub name: Token,
    pub value: Box<Expr>,
}

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub struct SuperExpr {
    pub keyword: Token,
    pub method: Token,
}

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub struct ThisExpr {
    pub keyword: Token,
}

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub struct LogicalExpr {
    pub left: Box<Expr>,
    pub operator: Token,
    pub right: Box<Expr>,
}

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub struct UnaryExpr {
    pub operator: Token,
    pub right: Box<Expr>,
}

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub struct VariableExpr {
    pub name: Token,
}

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub struct ListExpr {
    pub name: Token,
    pub elements: Vec<Object>,
}

pub trait ExprVisitor<T> {
    fn visit_assign_expr(&self, expr: &AssignExpr) -> Result<T, LoxError>;
    fn visit_call_expr(&self, expr: &CallExpr) -> Result<T, LoxError>;
    fn visit_get_expr(&self, expr: &GetExpr) -> Result<T, LoxError>;
    fn visit_binary_expr(&self, expr: &BinaryExpr) -> Result<T, LoxError>;
    fn visit_grouping_expr(&self, expr: &GroupingExpr) -> Result<T, LoxError>;
    fn visit_literal_expr(&self, expr: &LiteralExpr) -> Result<T, LoxError>;
    fn visit_set_expr(&self, expr: &SetExpr) -> Result<T, LoxError>;
    fn visit_super_expr(&self, expr: &SuperExpr) -> Result<T, LoxError>;
    fn visit_this_expr(&self, expr: &ThisExpr) -> Result<T, LoxError>;
    fn visit_logical_expr(&self, expr: &LogicalExpr) -> Result<T, LoxError>;
    fn visit_unary_expr(&self, expr: &UnaryExpr) -> Result<T, LoxError>;
    fn visit_variable_expr(&self, expr: &VariableExpr) -> Result<T, LoxError>;
    fn visit_list_expr(&self, expr: &ListExpr) -> Result<T, LoxError>;
}

impl AssignExpr {
    fn accept<T>(&self, visitor: &dyn ExprVisitor<T>) -> Result<T, LoxError> {
        visitor.visit_assign_expr(self)
    }
}

impl CallExpr {
    fn accept<T>(&self, visitor: &dyn ExprVisitor<T>) -> Result<T, LoxError> {
        visitor.visit_call_expr(self)
    }
}

impl GetExpr {
    fn accept<T>(&self, visitor: &dyn ExprVisitor<T>) -> Result<T, LoxError> {
        visitor.visit_get_expr(self)
    }
}

impl BinaryExpr {
    fn accept<T>(&self, visitor: &dyn ExprVisitor<T>) -> Result<T, LoxError> {
        visitor.visit_binary_expr(self)
    }
}

impl GroupingExpr {
    fn accept<T>(&self, visitor: &dyn ExprVisitor<T>) -> Result<T, LoxError> {
        visitor.visit_grouping_expr(self)
    }
}

impl LiteralExpr {
    fn accept<T>(&self, visitor: &dyn ExprVisitor<T>) -> Result<T, LoxError> {
        visitor.visit_literal_expr(self)
    }
}

impl SetExpr {
    fn accept<T>(&self, visitor: &dyn ExprVisitor<T>) -> Result<T, LoxError> {
        visitor.visit_set_expr(self)
    }
}

impl SuperExpr {
    fn accept<T>(&self, visitor: &dyn ExprVisitor<T>) -> Result<T, LoxError> {
        visitor.visit_super_expr(self)
    }
}

impl ThisExpr {
    fn accept<T>(&self, visitor: &dyn ExprVisitor<T>) -> Result<T, LoxError> {
        visitor.visit_this_expr(self)
    }
}

impl LogicalExpr {
    fn accept<T>(&self, visitor: &dyn ExprVisitor<T>) -> Result<T, LoxError> {
        visitor.visit_logical_expr(self)
    }
}

impl UnaryExpr {
    fn accept<T>(&self, visitor: &dyn ExprVisitor<T>) -> Result<T, LoxError> {
        visitor.visit_unary_expr(self)
    }
}

impl VariableExpr {
    fn accept<T>(&self, visitor: &dyn ExprVisitor<T>) -> Result<T, LoxError> {
        visitor.visit_variable_expr(self)
    }
}

impl ListExpr {
    fn accept<T>(&self, visitor: &dyn ExprVisitor<T>) -> Result<T, LoxError> {
        visitor.visit_list_expr(self)
    }
}

