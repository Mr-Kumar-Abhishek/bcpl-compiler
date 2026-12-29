# Software Requirements Specification (IEEE 830) — BCPL Compiler

| ID | Requirement | Sprint |
|----|-------------|--------|
| **FR-01** | Lex BCPL using `mpc-rs` (`mpc_parse_prefix`, `mpc_trivia`, `mpc_line_comment("//")`, `mpc_block_comment("/*", "*/")`). | Sprint 1 |
| **FR-02** | Support case-insensitive BCPL keywords, `$( ... $)` / `{ ... }` blocks, and `*N` / `*T` string escapes. | Sprint 1 |
| **FR-03** | Parse `LET x = e`, `LET f(args) = e`, `LET p(args) BE cmd`, `LET v = VEC n`, and `AND` mutually/parallel bindings. | Sprint 2 |
| **FR-04** | Parse `VALOF $( ... RESULTIS e $)` expressions and `cond -> e1, e2` conditionals. | Sprint 2 |
| **FR-05** | Parse `TEST c THEN a OR b`, `IF`, `UNLESS`, `WHILE`, `UNTIL`, `FOR i = a TO b [BY s] DO cmd`. | Sprint 2 |
| **FR-06** | Parse `SWITCHON e INTO $( CASE k: ... DEFAULT: ... ENDCASE $)` and `BREAK`. | Sprint 2 |
| **FR-07** | Parse word indirection (`v!i`, `!p`, `v!i := e`, `!p := e`) and address-of (`@x`). | Sprint 2 |
| **FR-08** | Parse `WRITEN(e)`, `WRITES(e)`, `WRITEF(fmt, ...)`, and `NEWLINE()`. | Sprint 2 |
| **FR-09** | Validate lexical scopes, arity, and `RESULTIS` inside `VALOF` in `src/sema.rs`. | Sprint 3 |
| **FR-10** | Lower AST to word-addressed stack bytecode (`src/bytecode.rs`) and execute deterministically (`src/vm.rs`). | Sprint 4 |
| **FR-11** | Emit standalone C99 source (`--emit-c`) compiling cleanly with `cc -std=c99 -O2`. | Sprint 4 |
| **FR-12** | Provide `bcplc <file.b> [--tokens] [--ast] [--emit-bc] [--emit-c] [--run]` CLI. | Sprint 4 |
