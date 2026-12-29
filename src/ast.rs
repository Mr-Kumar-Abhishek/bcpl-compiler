use crate::error::Span;

#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub stmts: Vec<Stmt>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Decl {
    LetVar {
        name: String,
        init: Expr,
        span: Span,
    },
    LetFn {
        name: String,
        params: Vec<String>,
        body: Expr,
        span: Span,
    },
    LetRoutine {
        name: String,
        params: Vec<String>,
        body: Box<Stmt>,
        span: Span,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct CaseArm {
    pub value: i64,
    pub stmts: Vec<Stmt>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    DeclGroup(Vec<Decl>),
    Assign {
        target: LValue,
        value: Expr,
        span: Span,
    },
    Block {
        stmts: Vec<Stmt>,
        span: Span,
    },
    If {
        cond: Expr,
        then_branch: Box<Stmt>,
        span: Span,
    },
    Unless {
        cond: Expr,
        then_branch: Box<Stmt>,
        span: Span,
    },
    Test {
        cond: Expr,
        then_branch: Box<Stmt>,
        or_branch: Box<Stmt>,
        span: Span,
    },
    While {
        cond: Expr,
        body: Box<Stmt>,
        span: Span,
    },
    Until {
        cond: Expr,
        body: Box<Stmt>,
        span: Span,
    },
    For {
        var: String,
        start: Expr,
        end: Expr,
        by: Option<Expr>,
        body: Box<Stmt>,
        span: Span,
    },
    Switchon {
        expr: Expr,
        cases: Vec<CaseArm>,
        default: Option<Vec<Stmt>>,
        span: Span,
    },
    Resultis {
        value: Expr,
        span: Span,
    },
    Break {
        span: Span,
    },
    Return {
        span: Span,
    },
    Finish {
        span: Span,
    },
    Call {
        callee: String,
        args: Vec<Expr>,
        span: Span,
    },
    Writen {
        value: Expr,
        span: Span,
    },
    Writes {
        value: Expr,
        span: Span,
    },
    Writef {
        fmt: Expr,
        args: Vec<Expr>,
        span: Span,
    },
    Newline {
        span: Span,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum LValue {
    Var(String, Span),
    Deref(Box<Expr>, Span),
    Index {
        base: Box<Expr>,
        index: Box<Expr>,
        span: Span,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnOp {
    Neg,
    Not,
    Deref,
    AddrOf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Shl,
    Shr,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    BitAnd,
    BitOr,
    Index,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Int(i64, Span),
    Bool(bool, Span),
    Str(String, Span),
    Ident(String, Span),
    VecAlloc {
        size: Box<Expr>,
        span: Span,
    },
    Unary {
        op: UnOp,
        expr: Box<Expr>,
        span: Span,
    },
    Binary {
        op: BinOp,
        left: Box<Expr>,
        right: Box<Expr>,
        span: Span,
    },
    Cond {
        cond: Box<Expr>,
        then_expr: Box<Expr>,
        else_expr: Box<Expr>,
        span: Span,
    },
    Call {
        callee: String,
        args: Vec<Expr>,
        span: Span,
    },
    Valof {
        stmts: Vec<Stmt>,
        span: Span,
    },
}

impl Expr {
    pub fn span(&self) -> Span {
        match self {
            Expr::Int(_, s) | Expr::Bool(_, s) | Expr::Str(_, s) | Expr::Ident(_, s) => *s,
            Expr::VecAlloc { span, .. }
            | Expr::Unary { span, .. }
            | Expr::Binary { span, .. }
            | Expr::Cond { span, .. }
            | Expr::Call { span, .. }
            | Expr::Valof { span, .. } => *span,
        }
    }
}
