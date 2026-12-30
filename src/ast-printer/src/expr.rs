use crate::error::*;
use crate::tokens::*;

pub enum Expr {
    Binary(BinaryExpr),
    Grouping(GroupingExpr),
    Literal(LiteralExpr),
    Unary(UnaryExpr),
}
pub struct BinaryExpr {
    left: Box<Expr>,
    opeartor: Token,
    right: Expr,
}

pub struct GroupingExpr {
    expression: Box<Expr>,
}

pub struct LiteralExpr {
    value: Object,
}

pub struct UnaryExpr {
    operator: Token,
    right: Expr,
}

pub trait ExprVisitor<T> {
    fn visit_binary_expr(&mut self, expr: &BinaryExpr) -> Result<T, LoxError>;
    fn visit_grouping_expr(&mut self, expr: &GroupingExpr) -> Result<T, LoxError>;
    fn visit_literal_expr(&mut self, expr: &LiteralExpr) -> Result<T, LoxError>;
    fn visit_unary_expr(&mut self, expr: &UnaryExpr) -> Result<T, LoxError>;
}

impl BinaryExpr {
    fn accept<T>(&mut self, visitor: &dyn ExprVisitor<T>) -> Result<T, LoxError> {
        visitor.visit_binary_expr(self)
    }
}

impl GroupingExpr {
    fn accept<T>(&mut self, visitor: &dyn ExprVisitor<T>) -> Result<T, LoxError> {
        visitor.visit_grouping_expr(self)
    }
}

impl LiteralExpr {
    fn accept<T>(&mut self, visitor: &dyn ExprVisitor<T>) -> Result<T, LoxError> {
        visitor.visit_literal_expr(self)
    }
}

impl UnaryExpr {
    fn accept<T>(&mut self, visitor: &dyn ExprVisitor<T>) -> Result<T, LoxError> {
        visitor.visit_unary_expr(self)
    }
}

