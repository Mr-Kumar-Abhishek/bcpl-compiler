use crate::ast::{BinOp, CaseArm, Decl, Expr, LValue, Program, Stmt, UnOp};
use crate::error::{BcplError, Span};
use crate::lexer::{Token, TokenKind};

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    pub fn parse_program(&mut self) -> Result<Program, BcplError> {
        let mut stmts = Vec::new();
        while !self.at_eof() {
            while self.eat(&TokenKind::Semi) {}
            if self.at_eof() {
                break;
            }
            stmts.push(self.parse_stmt()?);
            while self.eat(&TokenKind::Semi) {}
        }
        Ok(Program { stmts })
    }

    fn peek(&self) -> &Token {
        self.tokens.get(self.pos).unwrap_or_else(|| self.tokens.last().unwrap())
    }

    fn at_eof(&self) -> bool {
        matches!(self.peek().kind, TokenKind::Eof)
    }

    fn advance(&mut self) -> Token {
        let tok = self.peek().clone();
        if !self.at_eof() {
            self.pos += 1;
        }
        tok
    }

    fn eat(&mut self, kind: &TokenKind) -> bool {
        if &self.peek().kind == kind {
            self.advance();
            true
        } else {
            false
        }
    }

    fn expect(&mut self, kind: &TokenKind, expected_msg: &str) -> Result<Token, BcplError> {
        if &self.peek().kind == kind {
            Ok(self.advance())
        } else {
            Err(BcplError::Parse {
                span: self.peek().span,
                msg: format!("expected {expected_msg}, found {:?}", self.peek().kind),
            })
        }
    }

    fn expect_ident(&mut self) -> Result<(String, Span), BcplError> {
        match self.peek().kind.clone() {
            TokenKind::Ident(name) => {
                let span = self.advance().span;
                Ok((name, span))
            }
            _ => Err(BcplError::Parse {
                span: self.peek().span,
                msg: format!("expected identifier, found {:?}", self.peek().kind),
            }),
        }
    }

    fn parse_stmt(&mut self) -> Result<Stmt, BcplError> {
        let span = self.peek().span;
        match self.peek().kind.clone() {
            TokenKind::Let => Ok(Stmt::DeclGroup(self.parse_let_group()?)),
            TokenKind::LBlock => self.parse_block(),
            TokenKind::Resultis => {
                self.advance();
                let value = self.parse_expr()?;
                Ok(Stmt::Resultis { value, span })
            }
            TokenKind::Break => {
                self.advance();
                Ok(Stmt::Break { span })
            }
            TokenKind::Return => {
                self.advance();
                Ok(Stmt::Return { span })
            }
            TokenKind::Finish => {
                self.advance();
                Ok(Stmt::Finish { span })
            }
            TokenKind::If => {
                self.advance();
                let cond = self.parse_expr()?;
                self.expect(&TokenKind::Then, "'THEN' after IF condition")?;
                let then_branch = Box::new(self.parse_stmt()?);
                Ok(Stmt::If {
                    cond,
                    then_branch,
                    span,
                })
            }
            TokenKind::Unless => {
                self.advance();
                let cond = self.parse_expr()?;
                self.expect(&TokenKind::Then, "'THEN' after UNLESS condition")?;
                let then_branch = Box::new(self.parse_stmt()?);
                Ok(Stmt::Unless {
                    cond,
                    then_branch,
                    span,
                })
            }
            TokenKind::Test => {
                self.advance();
                let cond = self.parse_expr()?;
                self.expect(&TokenKind::Then, "'THEN' after TEST condition")?;
                let then_branch = Box::new(self.parse_stmt()?);
                if !self.eat(&TokenKind::Or) && !self.eat(&TokenKind::Else) {
                    return Err(BcplError::Parse {
                        span: self.peek().span,
                        msg: "expected 'OR' or 'ELSE' in TEST command".to_string(),
                    });
                }
                let or_branch = Box::new(self.parse_stmt()?);
                Ok(Stmt::Test {
                    cond,
                    then_branch,
                    or_branch,
                    span,
                })
            }
            TokenKind::While => {
                self.advance();
                let cond = self.parse_expr()?;
                self.expect(&TokenKind::Do, "'DO' after WHILE condition")?;
                let body = Box::new(self.parse_stmt()?);
                Ok(Stmt::While { cond, body, span })
            }
            TokenKind::Until => {
                self.advance();
                let cond = self.parse_expr()?;
                self.expect(&TokenKind::Do, "'DO' after UNTIL condition")?;
                let body = Box::new(self.parse_stmt()?);
                Ok(Stmt::Until { cond, body, span })
            }
            TokenKind::For => {
                self.advance();
                let (var, _) = self.expect_ident()?;
                self.expect(&TokenKind::Eq, "'=' after FOR variable")?;
                let start = self.parse_expr()?;
                self.expect(&TokenKind::To, "'TO' in FOR loop")?;
                let end = self.parse_expr()?;
                let by = if self.eat(&TokenKind::By) {
                    Some(self.parse_expr()?)
                } else {
                    None
                };
                self.expect(&TokenKind::Do, "'DO' in FOR loop")?;
                let body = Box::new(self.parse_stmt()?);
                Ok(Stmt::For {
                    var,
                    start,
                    end,
                    by,
                    body,
                    span,
                })
            }
            TokenKind::Switchon => self.parse_switchon(),
            TokenKind::Writen => {
                self.advance();
                self.expect(&TokenKind::LParen, "'(' after WRITEN")?;
                let value = self.parse_expr()?;
                self.expect(&TokenKind::RParen, "')' after WRITEN")?;
                Ok(Stmt::Writen { value, span })
            }
            TokenKind::Writes => {
                self.advance();
                self.expect(&TokenKind::LParen, "'(' after WRITES")?;
                let value = self.parse_expr()?;
                self.expect(&TokenKind::RParen, "')' after WRITES")?;
                Ok(Stmt::Writes { value, span })
            }
            TokenKind::Writef => {
                self.advance();
                self.expect(&TokenKind::LParen, "'(' after WRITEF")?;
                let fmt = self.parse_expr()?;
                let mut args = Vec::new();
                while self.eat(&TokenKind::Comma) {
                    args.push(self.parse_expr()?);
                }
                self.expect(&TokenKind::RParen, "')' after WRITEF")?;
                Ok(Stmt::Writef { fmt, args, span })
            }
            TokenKind::Newline => {
                self.advance();
                if self.eat(&TokenKind::LParen) {
                    self.expect(&TokenKind::RParen, "')' after NEWLINE(")?;
                }
                Ok(Stmt::Newline { span })
            }
            TokenKind::Bang => {
                self.advance();
                let ptr = self.parse_unary()?;
                self.expect(&TokenKind::Assign, "':=' after !ptr")?;
                let value = self.parse_expr()?;
                Ok(Stmt::Assign {
                    target: LValue::Deref(Box::new(ptr), span),
                    value,
                    span,
                })
            }
            TokenKind::Ident(name) => {
                self.advance();
                if self.eat(&TokenKind::Assign) {
                    let value = self.parse_expr()?;
                    Ok(Stmt::Assign {
                        target: LValue::Var(name, span),
                        value,
                        span,
                    })
                } else if self.eat(&TokenKind::Bang) {
                    let index = self.parse_postfix()?;
                    self.expect(&TokenKind::Assign, "':=' after vector element")?;
                    let value = self.parse_expr()?;
                    Ok(Stmt::Assign {
                        target: LValue::Index {
                            base: Box::new(Expr::Ident(name, span)),
                            index: Box::new(index),
                            span,
                        },
                        value,
                        span,
                    })
                } else if self.eat(&TokenKind::LParen) {
                    let args = self.parse_arg_list()?;
                    Ok(Stmt::Call {
                        callee: name,
                        args,
                        span,
                    })
                } else {
                    Err(BcplError::Parse {
                        span: self.peek().span,
                        msg: format!("expected ':=', '!', or '(' after '{name}'"),
                    })
                }
            }
            other => Err(BcplError::Parse {
                span,
                msg: format!("unexpected token {other:?} in statement"),
            }),
        }
    }

    fn parse_switchon(&mut self) -> Result<Stmt, BcplError> {
        let span = self.expect(&TokenKind::Switchon, "'SWITCHON'")?.span;
        let expr = self.parse_expr()?;
        self.expect(&TokenKind::Into, "'INTO' after SWITCHON expression")?;
        self.expect(&TokenKind::LBlock, "block opener after INTO")?;
        let mut cases = Vec::new();
        let mut default = None;
        while !matches!(self.peek().kind, TokenKind::RBlock | TokenKind::Eof) {
            while self.eat(&TokenKind::Semi) {}
            if matches!(self.peek().kind, TokenKind::RBlock | TokenKind::Eof) {
                break;
            }
            if self.eat(&TokenKind::Case) {
                let cspan = self.peek().span;
                let neg = self.eat(&TokenKind::Minus);
                let val = match self.advance().kind {
                    TokenKind::Int(v) => if neg { -v } else { v },
                    other => {
                        return Err(BcplError::Parse {
                            span: cspan,
                            msg: format!("expected integer constant after CASE, found {other:?}"),
                        })
                    }
                };
                self.expect(&TokenKind::Colon, "':' after CASE constant")?;
                let stmts = self.parse_case_body()?;
                cases.push(CaseArm {
                    value: val,
                    stmts,
                    span: cspan,
                });
            } else if self.eat(&TokenKind::Default) {
                self.expect(&TokenKind::Colon, "':' after DEFAULT")?;
                default = Some(self.parse_case_body()?);
            } else {
                return Err(BcplError::Parse {
                    span: self.peek().span,
                    msg: format!("expected CASE or DEFAULT in SWITCHON, found {:?}", self.peek().kind),
                });
            }
        }
        self.expect(&TokenKind::RBlock, "closing block delimiter for SWITCHON")?;
        Ok(Stmt::Switchon {
            expr,
            cases,
            default,
            span,
        })
    }

    fn parse_case_body(&mut self) -> Result<Vec<Stmt>, BcplError> {
        let mut stmts = Vec::new();
        while !matches!(
            self.peek().kind,
            TokenKind::Case | TokenKind::Default | TokenKind::RBlock | TokenKind::Eof
        ) {
            while self.eat(&TokenKind::Semi) {}
            if matches!(
                self.peek().kind,
                TokenKind::Case | TokenKind::Default | TokenKind::RBlock | TokenKind::Eof
            ) {
                break;
            }
            if self.eat(&TokenKind::Endcase) {
                break;
            }
            stmts.push(self.parse_stmt()?);
            while self.eat(&TokenKind::Semi) {}
        }
        Ok(stmts)
    }

    fn parse_block(&mut self) -> Result<Stmt, BcplError> {
        let span = self.expect(&TokenKind::LBlock, "block opener")?.span;
        let mut stmts = Vec::new();
        while !matches!(self.peek().kind, TokenKind::RBlock | TokenKind::Eof) {
            while self.eat(&TokenKind::Semi) {}
            if matches!(self.peek().kind, TokenKind::RBlock | TokenKind::Eof) {
                break;
            }
            stmts.push(self.parse_stmt()?);
            while self.eat(&TokenKind::Semi) {}
        }
        self.expect(&TokenKind::RBlock, "closing block delimiter")?;
        Ok(Stmt::Block { stmts, span })
    }

    fn parse_let_group(&mut self) -> Result<Vec<Decl>, BcplError> {
        self.expect(&TokenKind::Let, "'LET'")?;
        let mut decls = Vec::new();
        loop {
            let span = self.peek().span;
            let (name, _) = self.expect_ident()?;
            if self.eat(&TokenKind::LParen) {
                let params = self.parse_param_list()?;
                if self.eat(&TokenKind::Be) {
                    let body = Box::new(self.parse_stmt()?);
                    decls.push(Decl::LetRoutine {
                        name,
                        params,
                        body,
                        span,
                    });
                } else {
                    self.expect(&TokenKind::Eq, "'=' or 'BE' after LET parameter list")?;
                    let body = self.parse_expr()?;
                    decls.push(Decl::LetFn {
                        name,
                        params,
                        body,
                        span,
                    });
                }
            } else {
                self.expect(&TokenKind::Eq, "'=' in LET variable declaration")?;
                let init = self.parse_expr()?;
                decls.push(Decl::LetVar { name, init, span });
            }
            if !self.eat(&TokenKind::And) {
                break;
            }
        }
        Ok(decls)
    }

    fn parse_param_list(&mut self) -> Result<Vec<String>, BcplError> {
        let mut params = Vec::new();
        if !matches!(self.peek().kind, TokenKind::RParen) {
            loop {
                let (name, _) = self.expect_ident()?;
                params.push(name);
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
            }
        }
        self.expect(&TokenKind::RParen, "')' after parameter list")?;
        Ok(params)
    }

    fn parse_arg_list(&mut self) -> Result<Vec<Expr>, BcplError> {
        let mut args = Vec::new();
        if !matches!(self.peek().kind, TokenKind::RParen) {
            loop {
                args.push(self.parse_expr()?);
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
            }
        }
        self.expect(&TokenKind::RParen, "')' after argument list")?;
        Ok(args)
    }

    pub fn parse_expr(&mut self) -> Result<Expr, BcplError> {
        let cond = self.parse_or_expr()?;
        if self.eat(&TokenKind::Arrow) {
            let span = cond.span();
            let then_expr = Box::new(self.parse_expr()?);
            self.expect(&TokenKind::Comma, "',' in conditional '->'")?;
            let else_expr = Box::new(self.parse_expr()?);
            Ok(Expr::Cond {
                cond: Box::new(cond),
                then_expr,
                else_expr,
                span,
            })
        } else {
            Ok(cond)
        }
    }

    fn parse_or_expr(&mut self) -> Result<Expr, BcplError> {
        let mut left = self.parse_and_expr()?;
        while matches!(self.peek().kind, TokenKind::Pipe | TokenKind::Logor) {
            self.advance();
            let right = self.parse_and_expr()?;
            let span = left.span();
            left = Expr::Binary {
                op: BinOp::BitOr,
                left: Box::new(left),
                right: Box::new(right),
                span,
            };
        }
        Ok(left)
    }

    fn parse_and_expr(&mut self) -> Result<Expr, BcplError> {
        let mut left = self.parse_rel_expr()?;
        while matches!(self.peek().kind, TokenKind::Amp | TokenKind::Logand) {
            self.advance();
            let right = self.parse_rel_expr()?;
            let span = left.span();
            left = Expr::Binary {
                op: BinOp::BitAnd,
                left: Box::new(left),
                right: Box::new(right),
                span,
            };
        }
        Ok(left)
    }

    fn parse_rel_expr(&mut self) -> Result<Expr, BcplError> {
        let mut left = self.parse_shift_expr()?;
        loop {
            let op = match self.peek().kind {
                TokenKind::Eq => BinOp::Eq,
                TokenKind::Ne => BinOp::Ne,
                TokenKind::Lt => BinOp::Lt,
                TokenKind::Le => BinOp::Le,
                TokenKind::Gt => BinOp::Gt,
                TokenKind::Ge => BinOp::Ge,
                _ => break,
            };
            self.advance();
            let right = self.parse_shift_expr()?;
            let span = left.span();
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
                span,
            };
        }
        Ok(left)
    }

    fn parse_shift_expr(&mut self) -> Result<Expr, BcplError> {
        let mut left = self.parse_add_expr()?;
        loop {
            let op = match self.peek().kind {
                TokenKind::Shl => BinOp::Shl,
                TokenKind::Shr => BinOp::Shr,
                _ => break,
            };
            self.advance();
            let right = self.parse_add_expr()?;
            let span = left.span();
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
                span,
            };
        }
        Ok(left)
    }

    fn parse_add_expr(&mut self) -> Result<Expr, BcplError> {
        let mut left = self.parse_mul_expr()?;
        loop {
            let op = match self.peek().kind {
                TokenKind::Plus => BinOp::Add,
                TokenKind::Minus => BinOp::Sub,
                _ => break,
            };
            self.advance();
            let right = self.parse_mul_expr()?;
            let span = left.span();
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
                span,
            };
        }
        Ok(left)
    }

    fn parse_mul_expr(&mut self) -> Result<Expr, BcplError> {
        let mut left = self.parse_unary()?;
        loop {
            let op = match self.peek().kind {
                TokenKind::Star => BinOp::Mul,
                TokenKind::Slash => BinOp::Div,
                TokenKind::Rem => BinOp::Rem,
                _ => break,
            };
            self.advance();
            let right = self.parse_unary()?;
            let span = left.span();
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
                span,
            };
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expr, BcplError> {
        let span = self.peek().span;
        if self.eat(&TokenKind::Minus) {
            Ok(Expr::Unary {
                op: UnOp::Neg,
                expr: Box::new(self.parse_unary()?),
                span,
            })
        } else if self.eat(&TokenKind::Not) {
            Ok(Expr::Unary {
                op: UnOp::Not,
                expr: Box::new(self.parse_unary()?),
                span,
            })
        } else if self.eat(&TokenKind::Bang) {
            Ok(Expr::Unary {
                op: UnOp::Deref,
                expr: Box::new(self.parse_unary()?),
                span,
            })
        } else if self.eat(&TokenKind::At) {
            Ok(Expr::Unary {
                op: UnOp::AddrOf,
                expr: Box::new(self.parse_unary()?),
                span,
            })
        } else {
            self.parse_postfix()
        }
    }

    fn parse_postfix(&mut self) -> Result<Expr, BcplError> {
        let mut expr = self.parse_primary()?;
        while self.eat(&TokenKind::Bang) {
            let index = self.parse_primary()?;
            let span = expr.span();
            expr = Expr::Binary {
                op: BinOp::Index,
                left: Box::new(expr),
                right: Box::new(index),
                span,
            };
        }
        Ok(expr)
    }

    fn parse_primary(&mut self) -> Result<Expr, BcplError> {
        let tok = self.advance();
        match tok.kind {
            TokenKind::Int(v) => Ok(Expr::Int(v, tok.span)),
            TokenKind::True => Ok(Expr::Bool(true, tok.span)),
            TokenKind::False => Ok(Expr::Bool(false, tok.span)),
            TokenKind::Str(s) => Ok(Expr::Str(s, tok.span)),
            TokenKind::VecKw => {
                let size = self.parse_unary()?;
                Ok(Expr::VecAlloc {
                    size: Box::new(size),
                    span: tok.span,
                })
            }
            TokenKind::Ident(name) => {
                if self.eat(&TokenKind::LParen) {
                    let args = self.parse_arg_list()?;
                    Ok(Expr::Call {
                        callee: name,
                        args,
                        span: tok.span,
                    })
                } else {
                    Ok(Expr::Ident(name, tok.span))
                }
            }
            TokenKind::Valof => {
                let block = self.parse_block()?;
                match block {
                    Stmt::Block { stmts, .. } => Ok(Expr::Valof {
                        stmts,
                        span: tok.span,
                    }),
                    _ => unreachable!(),
                }
            }
            TokenKind::LParen => {
                let expr = self.parse_expr()?;
                self.expect(&TokenKind::RParen, "')' after parenthesized expression")?;
                Ok(expr)
            }
            other => Err(BcplError::Parse {
                span: tok.span,
                msg: format!("unexpected token {other:?} in expression"),
            }),
        }
    }
}

pub fn parse(tokens: Vec<Token>) -> Result<Program, BcplError> {
    Parser::new(tokens).parse_program()
}
