use std::rc::Rc;

use crate::error::*;
use crate::lox_list::LoxList;
use crate::tokens::*;
use crate::token_type::*;

// Scan the lox code and assign the token type
pub struct Scanner {
    source: Vec<char>,
    tokens: Vec<Token>,
    start: usize,
    current: usize,
    line: usize,
}

impl Scanner {
    pub fn new(source: &str) -> Self{
        Scanner {
            source: source.chars().collect(),
            tokens: Vec::new(),
            start: 0,
            current: 0,
            line: 1,
        }
    }
    
    pub fn scan_tokens(&mut self) -> Result<&Vec<Token>, LoxError> {
        let mut had_error: Option<LoxError> = None;
        while !self.is_at_end() {
            self.start = self.current;
            match self.scan_token() {
                Ok(_) => {},
                Err(e) => {
                    e.report("".to_string());
                    had_error = Some(e);
                }
            }
        }
        
        self.tokens.push(Token { 
            token_type: TokenType::Eof, 
            lexeme: "".to_string(), 
            literal: None, 
            line: self.line,
        });
        if let Some(e) = had_error {
            Err(e)
        } else {
            Ok(&self.tokens)
        }
    }

    fn is_at_end(&mut self) -> bool {
        self.current >= self.source.len()
    }

    fn scan_token(&mut self) -> Result<(), LoxError> {
        let c = self.advance();

        match c {
            '(' => self.add_token(TokenType::LeftParen),
            ')' => self.add_token(TokenType::RightParen),
            '{' => self.add_token(TokenType::LeftBrace),
            '}' => self.add_token(TokenType::RightBrace),
            ',' => self.add_token(TokenType::Comma),
            '.' => self.add_token(TokenType::Dot),
            '-' => self.add_token(TokenType::Minus),
            '+' => self.add_token(TokenType::Plus),
            ';' => self.add_token(TokenType::Semicolon),
            '*' => self.add_token(TokenType::Star),

            '!' => {
                let tok = 
                if self.is_match('=') {
                    TokenType::BangEqual 
                } else {
                    TokenType::Bang
                };
                self.add_token(tok);
            }

            '=' => {
                let tok = 
                if self.is_match('=') {
                    TokenType::EqualEqual 
                } else {
                    TokenType::Equal
                };
                self.add_token(tok);
            }

           '<' => {
                let tok = 
                if self.is_match('=') {
                    TokenType::LessEqual 
                } else {
                    TokenType::Less
                };
                self.add_token(tok);
            }

            '>' => {
                let tok = 
                if self.is_match('=') {
                    TokenType::GreaterEqual 
                } else {
                    TokenType::Greater
                };
                self.add_token(tok);
            }

            '/' => {
                if self.is_match('/') {
                    while let Some(ch) = self.peek() {
                        if ch != '\n' {
                            self.advance();
                        } else {
                            break;
                        }
                    }
                } else {
                    self.add_token(TokenType::Slash)
                }
            }

            ' ' | '\r' | '\t' => {}

            '\n' => {
                self.line += 1;
            }

            '"' => {
                self.string()?;
            }
            
            '0'..='9' => {
                self.number()?;
            }

            'o' => {
                if self.is_match('r') {
                    self.add_token(TokenType::Or);
                }
            }

            '[' => {
                self.list()?;
            }

            _ if c.is_ascii_alphabetic() || c == '_' => {
                self.identifier();
            }

            _ => {
                return Err(LoxError::error(
                    self.line, 
                    "Unexpected character".to_string(),
                ));
                
            }
        }

        Ok(())
    }

    fn identifier(&mut self) {
        while Scanner::is_alpha_numeric(self.peek()) {
            self.advance();
        } 
        let text: String = self.source[self.start..self.current].iter().collect();
        if let Some(type_token_type) = Scanner::keywords(text.as_str()) {
            self.add_token(type_token_type);
        } else {
            self.add_token(TokenType::Identifier);
        }    
    }

    fn keywords(check: &str) -> Option<TokenType> {
        match check {
            "and" => Some(TokenType::And),
            "class" => Some(TokenType::Class),
            "else" => Some(TokenType::Else),
            "false" => Some(TokenType::False),
            "for" => Some(TokenType::For),
            "fun" => Some(TokenType::Fun),
            "if" => Some(TokenType::If),
            "nil" => Some(TokenType::Nil),
            "or" => Some(TokenType::Or),
            "print" => Some(TokenType::Print),
            "return" => Some(TokenType::Return),
            "super" => Some(TokenType::Super),
            "this" => Some(TokenType::This),
            "true" => Some(TokenType::True),
            "var" => Some(TokenType::Var),
            "list" => Some(TokenType::List),
            "while" => Some(TokenType::While),
            "AssertTrue" => Some(TokenType::AssertTrue),
            "AssertFalse" => Some(TokenType::AssertFalse),
            "AssertEquals" => Some(TokenType::AssertEqual),
            _ => None,
        }
    }

    fn is_alpha_numeric(c: Option<char>) -> bool {
        if let Some(c) = c {
            c.is_ascii_alphabetic()
        } else {
            false
        }
       
    }

    fn is_digit(ch: Option<char>) -> bool {
        if let Some(ch )= ch {
            ch.is_ascii_digit()
        } else{
            false
        }
    }

    fn number(&mut self) -> Result<(), LoxError> {

        while Scanner::is_digit(self.peek()) {
            self.advance();
        }

        if self.peek() == Some('.') && Scanner::is_digit(self.peek_next()) {
            self.advance();

            while Scanner::is_digit(self.peek()) {
                self.advance();
            }
        }

        let value: String = self.source[self.start..self.current]
        .iter()
        .collect();
        let num: f64 = value.parse().unwrap();
        self.add_token_lit(TokenType::Number, Some(Object::Num(num)));

        Ok(())
    }

    fn peek_next(&mut self) -> Option<char> {
        if self.current + 1 >= self.source.len() {
            return Some('\0');
        }
        self.source.get(self.current+1).copied()
    }

    // Create list value assigned to a string
    fn list(&mut self) -> Result<(), LoxError> {
        let mut list_word = vec![];
        let mut line_start = self.start;
        
        let mut value: String = self.source[line_start..self.current-1].iter().collect();
        
        let mut count = 0;
        while let Some(ch) = self.peek() {
            match ch {
                ']' => {
                    if count == 2 || count == 0 {
                        value = self.source[line_start+1..self.current].iter().collect();
                        value = value.replace('"', "");
                        value = value.replace(' ', "");
                        if value == "" {
                            break;
                        }
                        list_word.push(value);
                        break;
                    } else {
                        return Err(LoxError::error(
                            self.line,
                            "Unmatched symbol.".to_string(),
                        ));
                    }
                }
                ',' => {
                    if count == 2 || count == 0 {
                        value = self.source[line_start+1..self.current].iter().collect();
                        value = value.replace('"', "");
                        value = value.replace(' ', "");
                        line_start = self.current;
                        list_word.push(value);
                        count = 0;
                    } else {
                        return Err(LoxError::error(
                            self.line,
                            "Unmatched symbol.".to_string(),
                        ));
                    }
                }
                '"' => {
                    if count == 0 {
                        count = 1;
                    } else if count == 1 {
                        count = 2;
                    } else {
                        return Err(LoxError::error(
                            self.line,
                            "Unmatched symbol.".to_string(),
                        ));
                    }
                }
                _  => {
                    {}
                }
            }
            self.advance();
        }
       
        if self.is_at_end() {
            return Err(LoxError::error(
                self.line,
                "Unterminated list.".to_string(),
            ));
        }

        self.advance();

        let mut new_list = LoxList::new("list".to_string(), vec![]);

        for i in list_word {
            new_list.push(Object::Str(i))?;
        }

        self.add_token_lit(TokenType::String, Some(Object::List(Rc::new(new_list.into()))));
        
        Ok(())
    }

    fn string(&mut self) -> Result<(), LoxError> {
        while let Some(ch) = self.peek() {
            match ch {
                '"' => {
                    break;
                }
                '\n' => {
                    self.line += 1;
                }
                _ => {}
            }
            self.advance();
        }
       
        if self.is_at_end() {
            return Err(LoxError::error(
                self.line,
                "Unterminated string.".to_string(),
            ));
        }

        self.advance();

        let value: String = self.source[self.start + 1..self.current-1]
        .iter()
        .collect();
        self.add_token_lit(TokenType::String, Some(Object::Str(value)));

        Ok(())
    }

    fn peek(&mut self) -> Option<char> {
       self.source.get(self.current).copied()
    }

    fn add_token(&mut self, token_type: TokenType) {
        self.add_token_lit(token_type, None);
    }

    fn add_token_lit(&mut self, token_type: TokenType, literal: Option<Object>) {
        let lexeme: String = self.source[self.start..self.current].iter().collect();
        self.tokens.push(Token::new(token_type, lexeme, literal, self.line));

    }

    fn is_match(&mut self, expected: char) -> bool {
        match self.source.get(self.current) {
            Some(ch) if *ch == expected => {
                self.current += 1;
                true
            }
            _ => false,
        }
    }

    fn advance(&mut self) -> char {
        let result = *self.source.get(self.current).unwrap();
        self.current += 1;
        result
    }
}
