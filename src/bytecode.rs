use crate::ast::{BinOp, Decl, Expr, LValue, Program, Stmt, UnOp};
use crate::error::BcplError;
use std::collections::HashMap;

/// Word-machine bytecode instruction set for 1967 BCPL.
#[derive(Debug, Clone, PartialEq)]
pub enum Op {
    PushWord(i64),
    PushStr(String),
    Load(String),
    Define(String),
    Store(String),
    AddrOf(String),
    VecAlloc,
    LoadMem,
    StoreMem,
    EnterScope,
    ExitScope,
    Neg,
    Not,
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Shl,
    Shr,
    BitAnd,
    BitOr,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    Jump(usize),
    JumpIfFalse(usize),
    Call { name: String, argc: usize },
    Return,
    ValofEnter,
    ValofReturn,
    Writen,
    Writes,
    Writef(usize),
    Newline,
    Pop,
    Halt,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FunctionMeta {
    pub name: String,
    pub params: Vec<String>,
    pub entry_ip: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BytecodeModule {
    pub code: Vec<Op>,
    pub functions: HashMap<String, FunctionMeta>,
}

struct Compiler {
    code: Vec<Op>,
    functions: HashMap<String, FunctionMeta>,
    loop_breaks: Vec<Vec<usize>>,
}

impl Compiler {
    fn new() -> Self {
        Self {
            code: Vec::new(),
            functions: HashMap::new(),
            loop_breaks: Vec::new(),
        }
    }

    fn emit(&mut self, op: Op) -> usize {
        let idx = self.code.len();
        self.code.push(op);
        idx
    }

    fn patch_jump(&mut self, idx: usize, target: usize) {
        match &mut self.code[idx] {
            Op::Jump(t) | Op::JumpIfFalse(t) => *t = target,
            _ => unreachable!("attempted to patch non-jump op"),
        }
    }

    fn compile_program(mut self, program: &Program) -> Result<BytecodeModule, BcplError> {
        for stmt in &program.stmts {
            self.compile_stmt(stmt)?;
        }
        self.emit(Op::Halt);
        Ok(BytecodeModule {
            code: self.code,
            functions: self.functions,
        })
    }

    fn compile_decl_group(&mut self, decls: &[Decl]) -> Result<(), CplOk> {
        // Compile functions/routines first (jumping over them), then variables
        for d in decls {
            match d {
                Decl::LetFn { name, params, body, .. } => {
                    let skip = self.emit(Op::Jump(0));
                    let entry_ip = self.code.len();
                    self.functions.insert(
                        name.clone(),
                        FunctionMeta {
                            name: name.clone(),
                            params: params.clone(),
                            entry_ip,
                        },
                    );
                    self.compile_expr(body)?;
                    self.emit(Op::Return);
                    let after = self.code.len();
                    self.patch_jump(skip, after);
                }
                Decl::LetRoutine { name, params, body, .. } => {
                    let skip = self.emit(Op::Jump(0));
                    let entry_ip = self.code.len();
                    self.functions.insert(
                        name.clone(),
                        FunctionMeta {
                            name: name.clone(),
                            params: params.clone(),
                            entry_ip,
                        },
                    );
                    self.compile_stmt(body)?;
                    self.emit(Op::PushWord(0));
                    self.emit(Op::Return);
                    let after = self.code.len();
                    self.patch_jump(skip, after);
                }
                Decl::LetVar { name, init, .. } => {
                    self.compile_expr(init)?;
                    self.emit(Op::Define(name.clone()));
                }
            }
        }
        Ok(())
    }

    fn compile_stmt(&mut self, stmt: &Stmt) -> Result<(), BcplError> {
        match stmt {
            Stmt::DeclGroup(decls) => self.compile_decl_group(decls),
            Stmt::Assign { target, value, .. } => match target {
                LValue::Var(name, _) => {
                    self.compile_expr(value)?;
                    self.emit(Op::Store(name.clone()));
                    Ok(())
                }
                LValue::Deref(ptr, _) => {
                    self.compile_expr(ptr)?;
                    self.compile_expr(value)?;
                    self.emit(Op::StoreMem);
                    Ok(())
                }
                LValue::Index { base, index, .. } => {
                    self.compile_expr(base)?;
                    self.compile_expr(index)?;
                    self.emit(Op::Add);
                    self.compile_expr(value)?;
                    self.emit(Op::StoreMem);
                    Ok(())
                }
            },
            Stmt::Block { stmts, .. } => {
                self.emit(Op::EnterScope);
                for s in stmts {
                    self.compile_stmt(s)?;
                }
                self.emit(Op::ExitScope);
                Ok(())
            }
            Stmt::If { cond, then_branch, .. } => {
                self.compile_expr(cond)?;
                let jf = self.emit(Op::JumpIfFalse(0));
                self.compile_stmt(then_branch)?;
                let end = self.code.len();
                self.patch_jump(jf, end);
                Ok(())
            }
            Stmt::Unless { cond, then_branch, .. } => {
                self.compile_expr(cond)?;
                self.emit(Op::Not);
                let jf = self.emit(Op::JumpIfFalse(0));
                self.compile_stmt(then_branch)?;
                let end = self.code.len();
                self.patch_jump(jf, end);
                Ok(())
            }
            Stmt::Test {
                cond,
                then_branch,
                or_branch,
                ..
            } => {
                self.compile_expr(cond)?;
                let jf = self.emit(Op::JumpIfFalse(0));
                self.compile_stmt(then_branch)?;
                let j_end = self.emit(Op::Jump(0));
                let else_ip = self.code.len();
                self.patch_jump(jf, else_ip);
                self.compile_stmt(or_branch)?;
                let end = self.code.len();
                self.patch_jump(j_end, end);
                Ok(())
            }
            Stmt::While { cond, body, .. } => {
                self.loop_breaks.push(Vec::new());
                let loop_start = self.code.len();
                self.compile_expr(cond)?;
                let jf = self.emit(Op::JumpIfFalse(0));
                self.compile_stmt(body)?;
                self.emit(Op::Jump(loop_start));
                let end = self.code.len();
                self.patch_jump(jf, end);
                for b in self.loop_breaks.pop().unwrap() {
                    self.patch_jump(b, end);
                }
                Ok(())
            }
            Stmt::Until { cond, body, .. } => {
                self.loop_breaks.push(Vec::new());
                let loop_start = self.code.len();
                self.compile_expr(cond)?;
                self.emit(Op::Not);
                let jf = self.emit(Op::JumpIfFalse(0));
                self.compile_stmt(body)?;
                self.emit(Op::Jump(loop_start));
                let end = self.code.len();
                self.patch_jump(jf, end);
                for b in self.loop_breaks.pop().unwrap() {
                    self.patch_jump(b, end);
                }
                Ok(())
            }
            Stmt::For {
                var,
                start,
                end,
                by,
                body,
                ..
            } => {
                let by_var = format!("__by_{var}_{}", self.code.len());
                let end_var = format!("__end_{var}_{}", self.code.len());
                self.emit(Op::EnterScope);
                self.compile_expr(start)?;
                self.emit(Op::Define(var.clone()));
                if let Some(b) = by {
                    self.compile_expr(b)?;
                } else {
                    self.emit(Op::PushWord(1));
                }
                self.emit(Op::Define(by_var.clone()));
                self.compile_expr(end)?;
                self.emit(Op::Define(end_var.clone()));

                self.loop_breaks.push(Vec::new());
                let loop_start = self.code.len();
                self.emit(Op::Load(by_var.clone()));
                self.emit(Op::PushWord(0));
                self.emit(Op::Ge);
                let jf_neg = self.emit(Op::JumpIfFalse(0));
                self.emit(Op::Load(var.clone()));
                self.emit(Op::Load(end_var.clone()));
                self.emit(Op::Le);
                let j_done = self.emit(Op::Jump(0));
                let neg_ip = self.code.len();
                self.patch_jump(jf_neg, neg_ip);
                self.emit(Op::Load(var.clone()));
                self.emit(Op::Load(end_var));
                self.emit(Op::Ge);
                let cond_done = self.code.len();
                self.patch_jump(j_done, cond_done);

                let jf_exit = self.emit(Op::JumpIfFalse(0));
                self.compile_stmt(body)?;
                self.emit(Op::Load(var.clone()));
                self.emit(Op::Load(by_var));
                self.emit(Op::Add);
                self.emit(Op::Store(var.clone()));
                self.emit(Op::Jump(loop_start));

                let exit_ip = self.code.len();
                self.patch_jump(jf_exit, exit_ip);
                for b in self.loop_breaks.pop().unwrap() {
                    self.patch_jump(b, exit_ip);
                }
                self.emit(Op::ExitScope);
                Ok(())
            }
            Stmt::Switchon {
                expr,
                cases,
                default,
                ..
            } => {
                let sw_var = format!("__sw_{}", self.code.len());
                self.emit(Op::EnterScope);
                self.compile_expr(expr)?;
                self.emit(Op::Define(sw_var.clone()));

                let mut end_jumps = Vec::new();
                for c in cases {
                    self.emit(Op::Load(sw_var.clone()));
                    self.emit(Op::PushWord(c.value));
                    self.emit(Op::Eq);
                    let jf = self.emit(Op::JumpIfFalse(0));
                    for s in &c.stmts {
                        self.compile_stmt(s)?;
                    }
                    end_jumps.push(self.emit(Op::Jump(0)));
                    let next_case = self.code.len();
                    self.patch_jump(jf, next_case);
                }
                if let Some(def_stmts) = default {
                    for s in def_stmts {
                        self.compile_stmt(s)?;
                    }
                }
                let end_ip = self.code.len();
                for j in end_jumps {
                    self.patch_jump(j, end_ip);
                }
                self.emit(Op::ExitScope);
                Ok(())
            }
            Stmt::Resultis { value, .. } => {
                self.compile_expr(value)?;
                self.emit(Op::ValofReturn);
                Ok(())
            }
            Stmt::Break { .. } => {
                let j = self.emit(Op::Jump(0));
                if let Some(top) = self.loop_breaks.last_mut() {
                    top.push(j);
                }
                Ok(())
            }
            Stmt::Return { .. } => {
                self.emit(Op::PushWord(0));
                self.emit(Op::Return);
                Ok(())
            }
            Stmt::Finish { .. } => {
                self.emit(Op::Halt);
                Ok(())
            }
            Stmt::Call { callee, args, .. } => {
                for a in args {
                    self.compile_expr(a)?;
                }
                self.emit(Op::Call {
                    name: callee.clone(),
                    argc: args.len(),
                });
                self.emit(Op::Pop);
                Ok(())
            }
            Stmt::Writen { value, .. } => {
                self.compile_expr(value)?;
                self.emit(Op::Writen);
                Ok(())
            }
            Stmt::Writes { value, .. } => {
                self.compile_expr(value)?;
                self.emit(Op::Writes);
                Ok(())
            }
            Stmt::Writef { fmt, args, .. } => {
                self.compile_expr(fmt)?;
                for a in args {
                    self.compile_expr(a)?;
                }
                self.emit(Op::Writef(args.len()));
                Ok(())
            }
            Stmt::Newline { .. } => {
                self.emit(Op::Newline);
                Ok(())
            }
        }
    }

    fn compile_expr(&mut self, expr: &Expr) -> Result<(), BcplError> {
        match expr {
            Expr::Int(v, _) => {
                self.emit(Op::PushWord(*v));
            }
            Expr::Bool(b, _) => {
                // In BCPL, TRUE = -1 (all 1s) and FALSE = 0
                self.emit(Op::PushWord(if *b { -1 } else { 0 }));
            }
            Expr::Str(s, _) => {
                self.emit(Op::PushStr(s.clone()));
            }
            Expr::Ident(n, _) => {
                self.emit(Op::Load(n.clone()));
            }
            Expr::VecAlloc { size, .. } => {
                self.compile_expr(size)?;
                self.emit(Op::VecAlloc);
            }
            Expr::Unary { op, expr, .. } => match op {
                UnOp::AddrOf => {
                    if let Expr::Ident(name, _) = expr.as_ref() {
                        self.emit(Op::AddrOf(name.clone()));
                    } else {
                        return Err(BcplError::Semantic {
                            span: expr.span(),
                            msg: "'@' requires a variable identifier".to_string(),
                        });
                    }
                }
                UnOp::Neg => {
                    self.compile_expr(expr)?;
                    self.emit(Op::Neg);
                }
                UnOp::Not => {
                    self.compile_expr(expr)?;
                    self.emit(Op::Not);
                }
                UnOp::Deref => {
                    self.compile_expr(expr)?;
                    self.emit(Op::LoadMem);
                }
            },
            Expr::Binary {
                op, left, right, ..
            } => {
                self.compile_expr(left)?;
                self.compile_expr(right)?;
                let code = match op {
                    BinOp::Add | BinOp::Index => Op::Add,
                    BinOp::Sub => Op::Sub,
                    BinOp::Mul => Op::Mul,
                    BinOp::Div => Op::Div,
                    BinOp::Rem => Op::Rem,
                    BinOp::Shl => Op::Shl,
                    BinOp::Shr => Op::Shr,
                    BinOp::BitAnd => Op::BitAnd,
                    BinOp::BitOr => Op::BitOr,
                    BinOp::Eq => Op::Eq,
                    BinOp::Ne => Op::Ne,
                    BinOp::Lt => Op::Lt,
                    BinOp::Le => Op::Le,
                    BinOp::Gt => Op::Gt,
                    BinOp::Ge => Op::Ge,
                };
                self.emit(code);
                if matches!(op, BinOp::Index) {
                    self.emit(Op::LoadMem);
                }
            }
            Expr::Cond {
                cond,
                then_expr,
                else_expr,
                ..
            } => {
                self.compile_expr(cond)?;
                let jf = self.emit(Op::JumpIfFalse(0));
                self.compile_expr(then_expr)?;
                let j_end = self.emit(Op::Jump(0));
                let else_ip = self.code.len();
                self.patch_jump(jf, else_ip);
                self.compile_expr(else_expr)?;
                let end = self.code.len();
                self.patch_jump(j_end, end);
            }
            Expr::Call { callee, args, .. } => {
                for a in args {
                    self.compile_expr(a)?;
                }
                self.emit(Op::Call {
                    name: callee.clone(),
                    argc: args.len(),
                });
            }
            Expr::Valof { stmts, .. } => {
                self.emit(Op::ValofEnter);
                for s in stmts {
                    self.compile_stmt(s)?;
                }
                self.emit(Op::PushWord(0));
                self.emit(Op::ValofReturn);
            }
        }
        Ok(())
    }
}

type CplOk = BcplError;

pub fn compile(program: &Program) -> Result<BytecodeModule, BcplError> {
    Compiler::new().compile_program(program)
}
