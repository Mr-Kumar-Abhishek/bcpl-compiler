use crate::error::{BcplError, Span};
use micro_parser_combinators_rust::{
    mpc_block_comment, mpc_digits, mpc_ident, mpc_line_comment, mpc_oneof, mpc_or,
    mpc_parse_prefix, mpc_string, mpc_string_lit, mpc_trivia, MpcParser,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind {
    Int(i64),
    Str(String),
    Ident(String),

    // BCPL Keywords
    Let,
    And,
    Be,
    Valof,
    Resultis,
    If,
    Unless,
    Test,
    Then,
    Or,
    Else,
    While,
    Until,
    For,
    To,
    By,
    Do,
    Switchon,
    Into,
    Case,
    Default,
    Endcase,
    Break,
    Return,
    Finish,
    VecKw,
    True,
    False,
    Rem,
    Not,
    Logand,
    Logor,
    Writen,
    Writes,
    Writef,
    Newline,

    // Operators & Delimiters
    Assign,   // :=
    Arrow,    // ->
    Le,       // <=
    Ge,       // >=
    Ne,       // ~= or <>
    Shl,      // <<
    Shr,      // >>
    Eq,       // =
    Lt,       // <
    Gt,       // >
    Plus,     // +
    Minus,    // -
    Star,     // *
    Slash,    // /
    Bang,     // !
    At,       // @
    Amp,      // &
    Pipe,     // |
    Colon,    // :
    LParen,   // (
    RParen,   // )
    Comma,    // ,
    Semi,     // ;
    LBlock,   // $( or {
    RBlock,   // $) or }
    Eof,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

fn keyword_or_ident(s: &str) -> TokenKind {
    match s.to_ascii_uppercase().as_str() {
        "LET" => TokenKind::Let,
        "AND" => TokenKind::And,
        "BE" => TokenKind::Be,
        "VALOF" => TokenKind::Valof,
        "RESULTIS" => TokenKind::Resultis,
        "IF" => TokenKind::If,
        "UNLESS" => TokenKind::Unless,
        "TEST" => TokenKind::Test,
        "THEN" => TokenKind::Then,
        "OR" => TokenKind::Or,
        "ELSE" => TokenKind::Else,
        "WHILE" => TokenKind::While,
        "UNTIL" => TokenKind::Until,
        "FOR" => TokenKind::For,
        "TO" => TokenKind::To,
        "BY" => TokenKind::By,
        "DO" => TokenKind::Do,
        "SWITCHON" => TokenKind::Switchon,
        "INTO" => TokenKind::Into,
        "CASE" => TokenKind::Case,
        "DEFAULT" => TokenKind::Default,
        "ENDCASE" => TokenKind::Endcase,
        "BREAK" => TokenKind::Break,
        "RETURN" => TokenKind::Return,
        "FINISH" => TokenKind::Finish,
        "VEC" => TokenKind::VecKw,
        "TRUE" => TokenKind::True,
        "FALSE" => TokenKind::False,
        "REM" => TokenKind::Rem,
        "NOT" => TokenKind::Not,
        "LOGAND" => TokenKind::Logand,
        "LOGOR" => TokenKind::Logor,
        "WRITEN" => TokenKind::Writen,
        "WRITES" => TokenKind::Writes,
        "WRITEF" => TokenKind::Writef,
        "NEWLINE" => TokenKind::Newline,
        _ => TokenKind::Ident(s.to_string()),
    }
}

fn unescape_bcpl_string(raw: &str) -> String {
    let inner = &raw[1..raw.len() - 1];
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c == '*' {
            match chars.next() {
                Some('N') | Some('n') => out.push('\n'),
                Some('T') | Some('t') => out.push('\t'),
                Some('S') | Some('s') => out.push(' '),
                Some('*') => out.push('*'),
                Some('"') => out.push('"'),
                Some(other) => {
                    out.push('*');
                    out.push(other);
                }
                None => out.push('*'),
            }
        } else if c == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// Tokenize BCPL source using `mpc-rs` (`mpc_parse_prefix`, `mpc_trivia`, `mpc_line_comment`, `mpc_block_comment`).
pub fn lex(source: &str) -> Result<Vec<Token>, BcplError> {
    let trivia_p = mpc_trivia(vec![
        mpc_line_comment("//"),
        mpc_block_comment("/*", "*/"),
    ]);
    let digits_p = mpc_digits();
    let str_p = mpc_string_lit();
    let ident_p = mpc_ident();
    let multi_op_p = mpc_or(vec![
        mpc_string(":="),
        mpc_string("->"),
        mpc_string("<="),
        mpc_string(">="),
        mpc_string("~="),
        mpc_string("<>"),
        mpc_string("<<"),
        mpc_string(">>"),
        mpc_string("$("),
        mpc_string("$)"),
    ]);
    let single_op_p = mpc_oneof("=<>+-*/!@&|:(),;{}");

    fn try_prefix<'a>(rest: &'a str, p: &MpcParser) -> Option<(String, usize, usize, &'a str)> {
        mpc_parse_prefix("<bcpl>", rest, p).ok().map(|m| {
            let s = m.val.downcast_ref::<String>().cloned().unwrap_or_default();
            (s, m.end.row as usize, m.end.col as usize, m.rest)
        })
    }

    let mut tokens = Vec::new();
    let mut rest = source;
    let mut line = 1usize;
    let mut col = 1usize;

    while !rest.is_empty() {
        // Skip whitespace and comments via mpc_trivia
        if let Ok(m) = mpc_parse_prefix("<bcpl>", rest, &trivia_p) {
            if m.rest.len() < rest.len() {
                if m.end.row > 0 {
                    line += m.end.row as usize;
                    col = m.end.col as usize + 1;
                } else {
                    col += m.end.col as usize;
                }
                rest = m.rest;
                continue;
            }
        }

        if rest.starts_with("/*") {
            return Err(BcplError::Lex {
                span: Span { line, col },
                msg: "unterminated block comment".to_string(),
            });
        }

        let span = Span { line, col };
        let ch = rest.chars().next().unwrap();

        if ch == '"' {
            if let Some((matched, drow, dcol, next_rest)) = try_prefix(rest, &str_p) {
                if matched.contains('\n') {
                    return Err(BcplError::Lex {
                        span,
                        msg: "newline inside string literal".to_string(),
                    });
                }
                tokens.push(Token {
                    kind: TokenKind::Str(unescape_bcpl_string(&matched)),
                    span,
                });
                let _ = drow;
                col += dcol;
                rest = next_rest;
                continue;
            }
            return Err(BcplError::Lex {
                span,
                msg: "unterminated string literal".to_string(),
            });
        }

        if ch.is_ascii_digit() {
            if let Some((matched, _, dcol, next_rest)) = try_prefix(rest, &digits_p) {
                let val = matched.parse::<i64>().map_err(|e| BcplError::Lex {
                    span,
                    msg: format!("invalid integer literal '{matched}': {e}"),
                })?;
                tokens.push(Token {
                    kind: TokenKind::Int(val),
                    span,
                });
                col += dcol;
                rest = next_rest;
                continue;
            }
        }

        if ch.is_ascii_alphabetic() || ch == '_' {
            if let Some((matched, _, dcol, next_rest)) = try_prefix(rest, &ident_p) {
                tokens.push(Token {
                    kind: keyword_or_ident(&matched),
                    span,
                });
                col += dcol;
                rest = next_rest;
                continue;
            }
        }

        if let Some((matched, _, dcol, next_rest)) = try_prefix(rest, &multi_op_p) {
            let kind = match matched.as_str() {
                ":=" => TokenKind::Assign,
                "->" => TokenKind::Arrow,
                "<=" => TokenKind::Le,
                ">=" => TokenKind::Ge,
                "~=" | "<>" => TokenKind::Ne,
                "<<" => TokenKind::Shl,
                ">>" => TokenKind::Shr,
                "$(" => TokenKind::LBlock,
                "$)" => TokenKind::RBlock,
                _ => unreachable!(),
            };
            tokens.push(Token { kind, span });
            col += dcol;
            rest = next_rest;
            continue;
        }

        if let Some((matched, _, dcol, next_rest)) = try_prefix(rest, &single_op_p) {
            let kind = match matched.as_str() {
                "=" => TokenKind::Eq,
                "<" => TokenKind::Lt,
                ">" => TokenKind::Gt,
                "+" => TokenKind::Plus,
                "-" => TokenKind::Minus,
                "*" => TokenKind::Star,
                "/" => TokenKind::Slash,
                "!" => TokenKind::Bang,
                "@" => TokenKind::At,
                "&" => TokenKind::Amp,
                "|" => TokenKind::Pipe,
                ":" => TokenKind::Colon,
                "(" => TokenKind::LParen,
                ")" => TokenKind::RParen,
                "," => TokenKind::Comma,
                ";" => TokenKind::Semi,
                "{" => TokenKind::LBlock,
                "}" => TokenKind::RBlock,
                _ => unreachable!(),
            };
            tokens.push(Token { kind, span });
            col += dcol;
            rest = next_rest;
            continue;
        }

        return Err(BcplError::Lex {
            span,
            msg: format!("unexpected character '{ch}'"),
        });
    }

    tokens.push(Token {
        kind: TokenKind::Eof,
        span: Span { line, col },
    });
    Ok(tokens)
}
