use crate::ast::{Decl, Expr, LValue, Program, Stmt};
use crate::error::{BcplError, Span};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SymbolKind {
    Var,
    Fn(usize),
}

pub struct SemanticAnalyzer {
    scopes: Vec<HashMap<String, SymbolKind>>,
    valof_depth: usize,
    loop_depth: usize,
}

impl SemanticAnalyzer {
    pub fn new() -> Self {
        Self {
            scopes: vec![HashMap::new()],
            valof_depth: 0,
            loop_depth: 0,
        }
    }

    fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    fn pop_scope(&mut self) {
        self.scopes.pop();
    }

    fn define(&mut self, name: &str, kind: SymbolKind) {
        if let Some(top) = self.scopes.last_mut() {
            top.insert(name.to_string(), kind);
        }
    }

    fn lookup(&self, name: &str) -> Option<SymbolKind> {
        for scope in self.scopes.iter().rev() {
            if let Some(k) = scope.get(name) {
                return Some(*k);
            }
        }
        None
    }

    pub fn analyze(&mut self, program: &Program) -> Result<(), BcplError> {
        for stmt in &program.stmts {
            self.check_stmt(stmt)?;
        }
        Ok(())
    }

    fn check_decl_group(&mut self, decls: &[Decl]) -> Result<(), BcplError> {
        // Pre-declare functions/routines so `LET ... AND ...` mutual recursion works
        for d in decls {
            match d {
                Decl::LetFn { name, params, .. } | Decl::LetRoutine { name, params, .. } => {
                    self.define(name, SymbolKind::Fn(params.len()));
                }
                Decl::LetVar { .. } => {}
            }
        }
        for d in decls {
            match d {
                Decl::LetVar { name, init, .. } => {
                    self.check_expr(init)?;
                    self.define(name, SymbolKind::Var);
                }
                Decl::LetFn { params, body, .. } => {
                    self.push_scope();
                    for p in params {
                        self.define(p, SymbolKind::Var);
                    }
                    self.check_expr(body)?;
                    self.pop_scope();
                }
                Decl::LetRoutine { params, body, .. } => {
                    self.push_scope();
                    for p in params {
                        self.define(p, SymbolKind::Var);
                    }
                    self.check_stmt(body)?;
                    self.pop_scope();
                }
            }
        }
        Ok(())
    }

    fn check_stmt(&mut self, stmt: &Stmt) -> Result<(), BcplError> {
        match stmt {
            Stmt::DeclGroup(decls) => self.check_decl_group(decls),
            Stmt::Assign { target, value, .. } => {
                self.check_expr(value)?;
                match target {
                    LValue::Var(name, span) => match self.lookup(name) {
                        Some(SymbolKind::Var) => Ok(()),
                        Some(SymbolKind::Fn(_)) => Err(BcplError::Semantic {
                            span: *span,
                            msg: format!("cannot assign to function/routine '{name}'"),
                        }),
                        None => Err(BcplError::Semantic {
                            span: *span,
                            msg: format!("undefined variable '{name}'"),
                        }),
                    },
                    LValue::Deref(ptr, _) => self.check_expr(ptr),
                    LValue::Index { base, index, .. } => {
                        self.check_expr(base)?;
                        self.check_expr(index)
                    }
                }
            }
            Stmt::Block { stmts, .. } => {
                self.push_scope();
                for s in stmts {
                    self.check_stmt(s)?;
                }
                self.pop_scope();
                Ok(())
            }
            Stmt::If { cond, then_branch, .. } | Stmt::Unless { cond, then_branch, .. } => {
                self.check_expr(cond)?;
                self.check_stmt(then_branch)
            }
            Stmt::Test {
                cond,
                then_branch,
                or_branch,
                ..
            } => {
                self.check_expr(cond)?;
                self.check_stmt(then_branch)?;
                self.check_stmt(or_branch)
            }
            Stmt::While { cond, body, .. } | Stmt::Until { cond, body, .. } => {
                self.check_expr(cond)?;
                self.loop_depth += 1;
                let res = self.check_stmt(body);
                self.loop_depth -= 1;
                res
            }
            Stmt::For {
                var,
                start,
                end,
                by,
                body,
                ..
            } => {
                self.check_expr(start)?;
                self.check_expr(end)?;
                if let Some(b) = by {
                    self.check_expr(b)?;
                }
                self.push_scope();
                self.define(var, SymbolKind::Var);
                self.loop_depth += 1;
                let res = self.check_stmt(body);
                self.loop_depth -= 1;
                self.pop_scope();
                res
            }
            Stmt::Switchon {
                expr,
                cases,
                default,
                ..
            } => {
                self.check_expr(expr)?;
                for c in cases {
                    for s in &c.stmts {
                        self.check_stmt(s)?;
                    }
                }
                if let Some(def) = default {
                    for s in def {
                        self.check_stmt(s)?;
                    }
                }
                Ok(())
            }
            Stmt::Resultis { value, span } => {
                if self.valof_depth == 0 {
                    return Err(BcplError::Semantic {
                        span: *span,
                        msg: "'RESULTIS' used outside of a 'VALOF' block".to_string(),
                    });
                }
                self.check_expr(value)
            }
            Stmt::Break { span } => {
                if self.loop_depth == 0 {
                    return Err(BcplError::Semantic {
                        span: *span,
                        msg: "'BREAK' used outside of a loop".to_string(),
                    });
                }
                Ok(())
            }
            Stmt::Return { .. } | Stmt::Finish { .. } | Stmt::Newline { .. } => Ok(()),
            Stmt::Call { callee, args, span } => self.check_call(callee, args, *span),
            Stmt::Writen { value, .. } | Stmt::Writes { value, .. } => self.check_expr(value),
            Stmt::Writef { fmt, args, .. } => {
                self.check_expr(fmt)?;
                for a in args {
                    self.check_expr(a)?;
                }
                Ok(())
            }
        }
    }

    fn check_call(&mut self, callee: &str, args: &[Expr], span: Span) -> Result<(), BcplError> {
        for a in args {
            self.check_expr(a)?;
        }
        match self.lookup(callee) {
            Some(SymbolKind::Fn(arity)) => {
                if args.len() != arity {
                    Err(BcplError::Semantic {
                        span,
                        msg: format!(
                            "function '{callee}' expects {arity} argument(s), got {}",
                            args.len()
                        ),
                    })
                } else {
                    Ok(())
                }
            }
            Some(SymbolKind::Var) => Err(BcplError::Semantic {
                span,
                msg: format!("'{callee}' is a variable, not callable"),
            }),
            None => Err(BcplError::Semantic {
                span,
                msg: format!("undefined function or routine '{callee}'"),
            }),
        }
    }

    fn check_expr(&mut self, expr: &Expr) -> Result<(), BcplError> {
        match expr {
            Expr::Int(_, _) | Expr::Bool(_, _) | Expr::Str(_, _) => Ok(()),
            Expr::Ident(name, span) => match self.lookup(name) {
                Some(_) => Ok(()),
                None => Err(BcplError::Semantic {
                    span: *span,
                    msg: format!("undefined identifier '{name}'"),
                }),
            },
            Expr::VecAlloc { size, .. } => self.check_expr(size),
            Expr::Unary { expr, .. } => self.check_expr(expr),
            Expr::Binary { left, right, .. } => {
                self.check_expr(left)?;
                self.check_expr(right)
            }
            Expr::Cond {
                cond,
                then_expr,
                else_expr,
                ..
            } => {
                self.check_expr(cond)?;
                self.check_expr(then_expr)?;
                self.check_expr(else_expr)
            }
            Expr::Call { callee, args, span } => self.check_call(callee, args, *span),
            Expr::Valof { stmts, .. } => {
                self.push_scope();
                self.valof_depth += 1;
                let res = (|| {
                    for s in stmts {
                        self.check_stmt(s)?;
                    }
                    Ok(())
                })();
                self.valof_depth -= 1;
                self.pop_scope();
                res
            }
        }
    }
}

pub fn analyze(program: &Program) -> Result<(), BcplError> {
    SemanticAnalyzer::new().analyze(program)
}
