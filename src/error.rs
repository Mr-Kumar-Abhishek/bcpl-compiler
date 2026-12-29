use std::fmt;

/// 1-based source location.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Span {
    pub line: usize,
    pub col: usize,
}

impl fmt::Display for Span {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.line, self.col)
    }
}

/// Unified BCPL compiler and runtime error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BcplError {
    Lex { span: Span, msg: String },
    Parse { span: Span, msg: String },
    Semantic { span: Span, msg: String },
    Runtime { msg: String },
}

impl fmt::Display for BcplError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BcplError::Lex { span, msg } => write!(f, "{span}: lexical error: {msg}"),
            BcplError::Parse { span, msg } => write!(f, "{span}: syntax error: {msg}"),
            BcplError::Semantic { span, msg } => write!(f, "{span}: semantic error: {msg}"),
            BcplError::Runtime { msg } => write!(f, "runtime error: {msg}"),
        }
    }
}

impl std::error::Error for BcplError {}
