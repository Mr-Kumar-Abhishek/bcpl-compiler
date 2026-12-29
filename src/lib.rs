//! Pure-Rust Compiler, Word-Memory VM, and C99 Backend for 1967 BCPL,
//! powered by `micro-parser-combinators-rust` (`mpc-rs`).

pub mod ast;
pub mod bytecode;
pub mod c_backend;
pub mod error;
pub mod lexer;
pub mod parser;
pub mod sema;
pub mod vm;

use ast::Program;
use bytecode::BytecodeModule;
use error::BcplError;
use lexer::Token;

pub fn lex(source: &str) -> Result<Vec<Token>, BcplError> {
    lexer::lex(source)
}

pub fn parse(source: &str) -> Result<Program, BcplError> {
    let tokens = lexer::lex(source)?;
    parser::parse(tokens)
}

pub fn analyze(source: &str) -> Result<Program, BcplError> {
    let program = parse(source)?;
    sema::analyze(&program)?;
    Ok(program)
}

pub fn compile_to_bytecode(source: &str) -> Result<BytecodeModule, BcplError> {
    let program = analyze(source)?;
    bytecode::compile(&program)
}

pub fn compile_and_run(source: &str) -> Result<String, BcplError> {
    let module = compile_to_bytecode(source)?;
    vm::execute(&module)
}

pub fn compile_to_c(source: &str) -> Result<String, BcplError> {
    let program = analyze(source)?;
    Ok(c_backend::emit_c(&program))
}
