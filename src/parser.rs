use std::rc::Rc;

use crate::tokens::*;
use crate::token_type::*;
use crate::error::*;
use crate::stmt::*;
use crate::expr::*;


// Create class instance
pub struct Parser {
    tokens: Vec<Token>,
    current: usize,
    had_error: bool,
}

// Create a Parser that will create an abstract tree syntax from Scanner
impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self{
        Parser { tokens, current: 0 , had_error: false}
    }

    pub fn parse(&mut self) -> Result<Vec<Stmt>, LoxError> {
        let mut statements = Vec::new();
        while !self.is_at_end() {
            statements.push(self.declaration()?);
        }

        Ok(statements)
    }

    fn statement(&mut self) -> Result<Stmt, LoxError> {
        if self.match_parser(&[TokenType::For]) {
            return self.for_statement();
        }
        if self.match_parser(&[TokenType::If]) {
            return self.if_statement();
        }
        if self.match_parser(&[TokenType::Print]) {
            return self.print_statement();
        }
        if self.match_parser(&[TokenType::Return]) {
            return self.return_statement();
        }
        if self.match_parser(&[TokenType::While]) {
            return self.while_statement();
        }
        if self.match_parser(&[TokenType::LeftBrace]) {
            return Ok(Stmt::Block( BlockStmt { statements: self.block()? }))
        }
        if self.match_parser(&[TokenType::AssertTrue]) {
            return self.assert_true_statement();
        }
        if self.match_parser(&[TokenType::AssertFalse]) {
            return self.assert_false_statement();
        }
        if self.match_parser(&[TokenType::AssertEqual]) {
            return self.assert_equal_statement();
        }
        self.expression_statement()
    }

    fn for_statement(&mut self) -> Result<Stmt, LoxError> {
        self.consume(TokenType::LeftParen, "Expect '(' after 'for'.".to_string())?;

        let initializer = if self.match_parser(&[TokenType::Semicolon]) {
            None
        } else if self.match_parser(&[TokenType::Var]) {
            Some(self.var_declaration()?)
        } else {
            Some(self.expression_statement()?)
        };

        let condition = if self.check(TokenType::Semicolon) {
            None
        } else {
            Some(self.expression()?)
        };

        self.consume(TokenType::Semicolon, "Expect ';' after loop condition.".to_string())?;

        let increment = if self.check(TokenType::RightParen) {
            None
        } else {
            Some(self.expression()?)
        };

        self.consume(TokenType::RightParen, "Expect ')' after for clauses.".to_string())?;

        let mut body = self.statement()?;

        if let Some(incr) = increment {
            body = Stmt::Block(BlockStmt {
                statements: vec![body, Stmt::Expression(ExpressionStmt { expression: incr })],
            });
        }

        body = Stmt::While(WhileStmt {
            condition: if let Some(cond) = condition {
                cond
            } else {
                Expr::Literal(LiteralExpr {
                    value: Some(Object::Bool(true)),
                })
            },
            body: Box::new(body),
        });

        if let Some(init) = initializer {
            body = Stmt::Block(BlockStmt {
                statements: vec![init, body],
            });
        }

        Ok(body)
    }

    fn while_statement(&mut self) -> Result<Stmt, LoxError> {
        self.consume(TokenType::LeftParen, "Expect '(' after 'while'.".to_string())?;
        let condition = self.expression()?;
        self.consume(TokenType::RightParen, "Expect ')' after 'while'.".to_string())?;
        let body = Box::new(self.statement()?);

        Ok(Stmt::While(WhileStmt { condition, body }))
    }

    fn if_statement(&mut self) -> Result<Stmt, LoxError> {
        self.consume(TokenType::LeftParen, "Expect '(' after 'if'.".to_string())?;
        let condition: Expr = self.expression()?;
        self.consume(TokenType::RightParen, "Expect ')' after 'if'.".to_string())?;

        let then_branch = Box::new(self.statement()?);
        let else_branch = if self.match_parser(&[TokenType::Else]) {
            Some(Box::new(self.statement()?))
        } else {
            None
        };

        Ok(Stmt::If(IfStmt {
            condition,
            then_branch,
            else_branch,
        }))

    }

    fn block(&mut self) -> Result<Vec<Stmt>, LoxError> {
        let mut statements = Vec::new();

        while !self.check(TokenType::RightBrace) && !self.is_at_end() {
            statements.push(self.declaration()?);
        }

        self.consume(TokenType::RightBrace, "Expect '}' after block.".to_string())?;
        Ok(statements)
    }
    
    fn print_statement(&mut self) -> Result<Stmt, LoxError> {
        let value = self.expression()?;
        self.consume(TokenType::Semicolon, "Expect ';' after value.".to_string())?;
        Ok(Stmt::Print(PrintStmt {
            expression: value
        }))
    }
    
    fn assert_true_statement(&mut self) -> Result<Stmt, LoxError> {      
        self.consume(TokenType::LeftParen, "Expect '(' after assert true.".to_string())?;
        let condition = self.expression()?;
        self.consume(TokenType::RightParen, "Expect ')' after assert true.".to_string())?;
        self.consume(TokenType::Semicolon, "Expect ';' after assert true.".to_string())?;

        Ok(Stmt::AssertTrue(AssertTrueStmt {
            condition,
        }))
    }

    fn assert_false_statement(&mut self) -> Result<Stmt, LoxError> {      
        self.consume(TokenType::LeftParen, "Expect '(' after assert false.".to_string())?;
        let condition = self.expression()?;
        self.consume(TokenType::RightParen, "Expect ')' after assert false.".to_string())?;
        self.consume(TokenType::Semicolon, "Expect ';' after assert false.".to_string())?;

        Ok(Stmt::AssertFalse(AssertFalseStmt {
            condition,
        }))
    }

    fn assert_equal_statement(&mut self) -> Result<Stmt, LoxError> { 
        self.consume(TokenType::LeftParen, "Expect '(' after 'test'.".to_string())?;
        let mut statements = Vec::new();

        while !self.check(TokenType::Comma) {
            statements.push(self.expression()?);
        }

        self.consume(TokenType::Comma, "Expect ',' after block.".to_string())?;

        while !self.check(TokenType::RightParen) {
            statements.push(self.expression()?);
        }

        self.consume(TokenType::RightParen, "Expect ')' after 'test'.".to_string())?;
        self.consume(TokenType::Semicolon, "Expect ';' after test.".to_string())?;

        Ok(Stmt::AssertEquals(AssertEqualsStmt {
            expression: statements,
        }))
    }

    fn return_statement(&mut self) -> Result<Stmt, LoxError> {
        let keyword = self.previous();
        let value = if self.check(TokenType::Semicolon) {
            None
        } else {
            Some(self.expression()?)
        };

        self.consume(TokenType::Semicolon, 
            "Expect ';' after return value".to_string())?;

        return Ok(Stmt::Return(ReturnStmt { keyword, value }))
    }

    fn expression_statement(&mut self) -> Result<Stmt, LoxError> {
        let expr = self.expression()?;
        self.consume(TokenType::Semicolon, "Expect ';' after expression.".to_string())?;
        Ok(Stmt::Expression(ExpressionStmt {
            expression: expr
        }))
    }

    fn assignment(&mut self) -> Result<Expr, LoxError> {
        let expr = self.or()?;
        if self.match_parser(&[TokenType::Equal]) {
            let equals = self.previous().clone();
            let value = self.assignment()?;

            if let Expr::Variable(expr) = expr {
                return Ok(Expr::Assign(AssignExpr {
                    name : expr.name,
                    value : Box::new(value),
                }))
            } else if let Expr::List(expr) = expr {
                return Ok(Expr::List(ListExpr {
                    name: expr.name,
                    elements : expr.elements,
                }))
            } else if let Expr::Get(expr) = expr {
                let get = GetExpr { 
                    object: expr.object, 
                    name: expr.name 
                };
                return Ok(Expr::Set(SetExpr { 
                    object: get.object, 
                    name: get.name, 
                    value: Box::new(value), 
                }));
            }
            return Err(LoxError::parse_error(equals, "Invalid assignmnet target.".to_string()));
        }

        Ok(expr)
    }

    fn or(&mut self) -> Result<Expr, LoxError> {
        let mut expr = self.and()?;

        while self.match_parser(&[TokenType::Or]) {
            let operator = self.previous().clone();
            let right = Box::new(self.and()?);
            expr = Expr::Logical(LogicalExpr {
                left: Box::new(expr),
                operator,
                right,
            });
        }

        Ok(expr)
    }

    fn and(&mut self) -> Result<Expr, LoxError> {
        let mut expr = self.equality()?;

        while self.match_parser(&[TokenType::And]) {
            let operator = self.previous();
            let right = Box::new(self.equality()?);
            expr = Expr::Logical(
                LogicalExpr { 
                    left: Box::new(expr), 
                    operator, 
                    right,
                });
        }
        Ok(expr)
    }

    fn expression(&mut self) -> Result<Expr, LoxError> {
        self.assignment()
    }

    fn declaration(&mut self) -> Result<Stmt, LoxError> {
        let result = if self.match_parser(&[TokenType::Class]) {
            self.class_declaration()
        } else if self.match_parser(&[TokenType::Fun]) {
            self.function("function")
        } else if self.match_parser(&[TokenType::Var]) {
            self.var_declaration()
        } else if self.match_parser(&[TokenType::List]) {
            self.var_declaration()
        } else {
            self.statement()
        };

        if result.is_err() {
            self.synchronize();
        }

        result
    }

    fn class_declaration(&mut self) -> Result<Stmt, LoxError> {
        let name = self.consume(
            TokenType::Identifier,
            "Expect class name.".to_string()
        )?;

        let superclass: Option<VariableExpr> = if self.match_parser(&[TokenType::Less]) {
            self.consume(TokenType::Identifier, 
                "Expect superclass name.".to_string())?;
            Some(VariableExpr{name: self.previous()})
        } else {
            None
        };

        self.consume(
            TokenType::LeftBrace, 
            "Expect '{' before class body.".to_string()
        )?;

        let mut methods: Vec<FunctionStmt> = Vec::new();
        while !self.check(TokenType::RightBrace) && !self.is_at_end() {
            if let Stmt::Function(method) = self.function("method")? {
                methods.push(method);
            }
        }
        self.consume(TokenType::RightBrace,
        "Expect '}' after class body.".to_string()
        )?;

        return Ok(Stmt::Class(ClassStmt { 
            name,
            superclass, 
            methods,
        }))

    }

    fn function(&mut self, kind: &str) -> Result<Stmt, LoxError> {
        let name = self.consume(
            TokenType::Identifier, 
            format!("Expect {kind} name."))?;
            
        self.consume(
            TokenType::LeftParen, 
            format!("Expect '(' after {kind} name."))?;
            
        let mut parameters = Vec::new();

        if !self.check(TokenType::RightParen) {
            parameters.push(
                self.consume(
                    TokenType::Identifier, 
                    "Expect parameter name.".to_string())?);
            while self.match_parser(&[TokenType::Comma]) {
                if parameters.len() >= 255 {
                    let tok = self.peek();
                    self.error(
                        tok, 
                        "Can't have more than 255 arguments.".to_string());
                };
                parameters.push(
                    self.consume(
                        TokenType::Identifier, 
                        "Expect parameter name.".to_string())?);
            }
        };

        self.consume(TokenType::RightParen, "Expect ')' after parameters.".to_string())?;
        
        self.consume(TokenType::LeftBrace, format!("Expect '{{' before {kind} body."))?;

        let body = Rc::new(self.block()?);
        return Ok(Stmt::Function(
            FunctionStmt { 
                name, 
                params: Rc::new(parameters),
                body,
            }))

    }

    fn var_declaration(&mut self) -> Result<Stmt, LoxError> {
        let name = self.consume(
            TokenType::Identifier,
            "Expect variable name.".to_string())?;
        
        let initializer = if self.match_parser(&[TokenType::Equal]) {
            Some(self.expression()?)
        } else {
            None
        };

        self.consume(TokenType::Semicolon, 
            "Expect ';' after variable declaration.".to_string())?;

        Ok(Stmt::Var(VarStmt {
            name,
            initializer,
        }))
    }

    fn equality(&mut self) -> Result<Expr, LoxError> {
        let mut expr = self.comparison()?;

        while self.match_parser(&[TokenType::BangEqual, TokenType::EqualEqual]) {
            let operator: Token = self.previous();
            let right: Expr = self.comparison()?;
            expr = Expr::Binary(BinaryExpr{ 
                left: Box::new(expr), 
                operator, 
                right: Box::new(right) 
            });
        }

        Ok(expr)
    }

    fn comparison(&mut self) -> Result<Expr, LoxError> {
        let mut expr = self.term()?;

        while self.match_parser(&[TokenType::Greater, TokenType::GreaterEqual, TokenType::Less, TokenType:: LessEqual]) {
            let operator: Token = self.previous();
            let right: Expr = self.term()?;
            expr = Expr::Binary(BinaryExpr {
                left: Box::new(expr),
                operator,
                right: Box::new(right)
            });
        }
        Ok(expr)
    }

    fn term(&mut self) -> Result<Expr, LoxError> {
        let mut expr = self.factor()?;

        while self.match_parser(&[TokenType::Minus, TokenType::Plus]) {
            let operator: Token = self.previous();
            let right: Expr = self.factor()?;
            expr = Expr::Binary(BinaryExpr {
                left: Box::new(expr),
                operator,
                right: Box::new(right)
            });
        }
        Ok(expr)
    }

    fn factor(&mut self) -> Result<Expr, LoxError> {
        let mut expr = self.unary()?;

        while self.match_parser(&[TokenType::Slash, TokenType::Star]) {
            let operator: Token = self.previous();
            let right: Expr = self.unary()?;
            expr = Expr::Binary(BinaryExpr {
                left: Box::new(expr),
                operator,
                right: Box::new(right)
            });
        }
        Ok(expr)
    }

    fn unary(&mut self) -> Result<Expr, LoxError> {
        if self.match_parser(&[TokenType::Bang, TokenType::Minus]) {
            let operator: Token = self.previous();
            let right: Expr = self.unary()?;
            return Ok(Expr::Unary(UnaryExpr {
                operator,
                right: Box::new(right)
            }));
        }
        
        Ok(self.call()?)
    }

    fn call(&mut self) -> Result<Expr, LoxError> {
        let mut expr = self.primary()?;

        loop {
            if self.match_parser(&[TokenType::LeftParen]) {
                expr = self.finish_call(&Rc::new(expr))?;
            } else if self.match_parser(&[TokenType::Dot]){
                let name = self.consume(
                    TokenType::Identifier, 
                    "Expect property name after '.'.".to_string()
                )?;
                expr = Expr::Get(GetExpr { object: Box::new(expr), name })
            } else {
                break;
            }
        }

        Ok(expr)
    }

    fn finish_call(&mut self, callee: &Rc<Expr>) -> Result<Expr, LoxError> {
        let mut arguments = Vec::new();

        if !self.check(TokenType::RightParen) {
            arguments.push(self.expression()?);
            while self.match_parser(&[TokenType::Comma]) {
                if arguments.len() >= 255 {
                    let tok = self.peek();
                    self.error(tok, 
                    "Can't have more than 255 arguments.".to_string());
                } else {
                    arguments.push(self.expression()?);
                }
            }
        }
        let paren = self.consume(TokenType::RightParen, 
            "Expect ')' after arguments.".to_string())?;

        return Ok(Expr::Call(CallExpr { 
            callee: Rc::clone(callee), 
            paren, 
            arguments 
        }))
    }

    fn primary(&mut self) -> Result<Expr, LoxError> {
        if self.match_parser(&[TokenType::False]) {
            return Ok(Expr::Literal(LiteralExpr { value: Some(Object::Bool(false))}));
        } 
        if self.match_parser(&[TokenType::True]) {
            return Ok(Expr::Literal(LiteralExpr { value: Some(Object::Bool(true))}));
        } 
        if self.match_parser(&[TokenType::Nil]) {
            return Ok(Expr::Literal(LiteralExpr { value: Some(Object::Nil)}));
        }  

        if self.match_parser(&[TokenType::Number, TokenType::String]) {
            return Ok(Expr::Literal(LiteralExpr { value: self.previous().literal}));
        }
        
    
        if self.match_parser(&[TokenType::LeftBracket]) {
            let mut elements = Vec::new();
            let b = self.previous().literal;

            let a: Option<Object> = if self.match_parser(&[TokenType::False]) {
                    Some(Object::Bool(false))
                } 
                else if self.match_parser(&[TokenType::True]) {
                    Some(Object::Bool(true))
                } 
                else if self.match_parser(&[TokenType::Nil]) {
                    Some(Object::Nil)
                }  
                else if self.match_parser(&[TokenType::Number, TokenType::String]) {
                    b
                } else {
                    Some(Object::Nil)
                };

            if !self.check(TokenType::RightBracket) {
                elements.push(a.unwrap());
                while self.match_parser(&[TokenType::Comma]) {
                    let b = self.previous().literal;
                    let a: Option<Object> = if self.match_parser(&[TokenType::False]) {
                        Some(Object::Bool(false))
                    } 
                    else if self.match_parser(&[TokenType::True]) {
                        Some(Object::Bool(true))
                    } 
                    else if self.match_parser(&[TokenType::Nil]) {
                        Some(Object::Nil)
                    }  
                    else if self.match_parser(&[TokenType::Number, TokenType::String]) {
                        b
                    } else {
                        Some(Object::Nil)
                    };
                    elements.push(a.unwrap());
                }
            }
        
            self.consume(TokenType::RightBracket, "Expect ']' after list elements.".to_string())?;
            
            return Ok(Expr::List(ListExpr {
                name: Token {
                    token_type: TokenType::Identifier,
                    lexeme: "".to_string(),
                    literal: None,
                    line: 0,
                },
                elements,
            }));
        }

        if self.match_parser(&[TokenType::Super]) {
            let keyword = self.previous();
            self.consume(TokenType::Dot,
            "Expect '.' after 'super'".to_string())?;
            let method = self.consume(
                TokenType::Identifier,
            "Expect superclass method name".to_string())?;
            return Ok(Expr::Super(SuperExpr { keyword, method }))
        }

        if self.match_parser(&[TokenType::This]) {
            return Ok(Expr::This(ThisExpr { keyword: self.previous() }))
        }

        if self.match_parser(&[TokenType::Identifier]) {
            return Ok(Expr::Variable(VariableExpr { name: self.previous() }))
        }

        if self.match_parser(&[TokenType::LeftParen]) {
            let expr: Expr = self.expression()?;
            self.consume(TokenType::RightParen, "Expect ')' after expression.".to_string())?;

            return Ok(Expr::Grouping( GroupingExpr { 
                    expression: Box::new(expr) }));
        }
        
        Err(LoxError::error(0, "Expect expression.".to_string()))
    }

    fn consume(&mut self, ttype: TokenType, message: String) -> Result<Token, LoxError> {
        if self.check(ttype) {
            Ok(self.advance())
        } else {
            let tok = self.peek();
            Err(self.error(tok, message))
        }
    }
    fn match_parser(&mut self, types: &[TokenType]) -> bool {
        for type_parser in types {
            if self.check(type_parser.clone()) {
                self.advance();
                return true;
            }
        }
        return false;
    }

    fn check(&mut self, type_parser: TokenType) -> bool {
        if self.is_at_end() {
            false
        } else {
            self.peek().token_type == type_parser
        }
    }

    fn advance(&mut self) -> Token {
        if !self.is_at_end() {
            self.current += 1;
        }
        self.previous()
    }

    fn is_at_end(&mut self) -> bool {
        self.peek().token_type == TokenType::Eof
    }

    fn peek(&mut self) -> Token {
        self.tokens[self.current].clone()
    }

    fn previous(&self) -> Token {
        self.tokens[self.current - 1].clone()
    }

    fn error(&mut self, token: Token, message: String) -> LoxError {
        self.had_error = true;
        LoxError::parse_error(token, message)
    }

    fn synchronize(&mut self) {
        self.advance();

        while !self.is_at_end() {
            if self.previous().token_type == TokenType::Semicolon {
                return;
            }

            if matches!(self.peek().token_type, 
                TokenType::Class |  TokenType::Fun | TokenType::Var | 
                TokenType::For | TokenType::If | TokenType::While |
                TokenType::Print | TokenType::Return | TokenType::List) {
                    return; 
                }

            self.advance();
        }
    }

    
}
