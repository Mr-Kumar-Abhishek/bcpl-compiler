use bcpl_compiler::error::BcplError;
use bcpl_compiler::lexer::TokenKind;
use bcpl_compiler::{analyze, compile_and_run, compile_to_bytecode, compile_to_c, lex, parse};
use std::process::Command;

#[test]
fn lexer_uses_mpc_rs_trivia_and_bcpl_escapes() {
    let src = r#"
// line comment
/* block
   comment */
LET s = "hi*N"
LET v = VEC 3
v!0 := 42
"#;
    let toks = lex(src).expect("lex should succeed");
    assert!(toks.iter().any(|t| t.kind == TokenKind::Let));
    assert!(toks.iter().any(|t| t.kind == TokenKind::VecKw));
    assert!(toks.iter().any(|t| t.kind == TokenKind::Bang));
    assert!(toks.iter().any(|t| t.kind == TokenKind::Assign));
    assert!(toks.iter().any(|t| t.kind == TokenKind::Str("hi\n".to_string())));
}

#[test]
fn lexer_rejects_unterminated_comment_and_bad_char() {
    assert!(matches!(lex("/* open"), Err(BcplError::Lex { .. })));
    assert!(matches!(lex("LET x = $"), Err(BcplError::Lex { .. })));
}

#[test]
fn parser_and_sema_validate_valof_break_and_arity() {
    assert!(parse(include_str!("../examples/vectors.b")).is_ok());
    assert!(matches!(analyze("RESULTIS 1"), Err(BcplError::Semantic { .. })));
    assert!(matches!(analyze("BREAK"), Err(BcplError::Semantic { .. })));
    assert!(matches!(
        analyze("LET f(a, b) = a + b\nWRITEN(f(1))"),
        Err(BcplError::Semantic { .. })
    ));
}

#[test]
fn vm_executes_factorial_with_writef() {
    let out = compile_and_run(include_str!("../examples/factorial.b")).unwrap();
    assert_eq!(
        out,
        "fact(1) = 1\nfact(2) = 2\nfact(3) = 6\nfact(4) = 24\nfact(5) = 120\nfact(6) = 720\n"
    );
}

#[test]
fn vm_executes_vectors_addrof_and_valof() {
    let out = compile_and_run(include_str!("../examples/vectors.b")).unwrap();
    assert_eq!(out, "sum=150, !p=150\n");
}

#[test]
fn vm_executes_switchon_and_test_or() {
    let out = compile_and_run(include_str!("../examples/switchon.b")).unwrap();
    assert_eq!(out, "one\ntwo\nodd\neven\nodd\n");
}

#[test]
fn vm_executes_mutual_recursion_and_for_by() {
    let src = r#"
LET even(n) = n = 0 -> TRUE, odd(n - 1)
AND odd(n) = n = 0 -> FALSE, even(n - 1)

FOR i = 6 TO 0 BY -2 DO $(
    TEST even(i) THEN WRITEN(i) OR WRITES("?")
    WRITES(" ")
$)
"#;
    let out = compile_and_run(src).unwrap();
    assert_eq!(out, "6 4 2 0 ");
}

#[test]
fn bytecode_and_c99_backend_compile_and_match_vm() {
    let src = include_str!("../examples/factorial.b");
    let bc = compile_to_bytecode(src).unwrap();
    assert!(!bc.code.is_empty());

    let c_src = compile_to_c(src).unwrap();
    assert!(c_src.contains("int main(void)"));

    if let Ok(status) = Command::new("cc").arg("--version").output() {
        if status.status.success() {
            let tmp = std::env::temp_dir();
            let c_path = tmp.join("bcpl_test_fact.c");
            let bin_path = tmp.join("bcpl_test_fact");
            std::fs::write(&c_path, &c_src).unwrap();
            let cc = Command::new("cc")
                .args(["-std=c99", "-O2", c_path.to_str().unwrap(), "-o", bin_path.to_str().unwrap()])
                .output()
                .unwrap();
            assert!(cc.status.success(), "cc failed: {}", String::from_utf8_lossy(&cc.stderr));
            let run = Command::new(&bin_path).output().unwrap();
            assert_eq!(
                String::from_utf8_lossy(&run.stdout),
                "fact(1) = 1\nfact(2) = 2\nfact(3) = 6\nfact(4) = 24\nfact(5) = 120\nfact(6) = 720\n"
            );
            let _ = std::fs::remove_file(&c_path);
            let _ = std::fs::remove_file(&bin_path);
        }
    }
}
