# Software Design Document (IEEE 1016) — BCPL Compiler

```mermaid
flowchart LR
    SRC["BCPL Source (.b)"] --> LEX["1. mpc-rs Lexer (mpc_parse_prefix + mpc_trivia)"]
    LEX --> PARSE["2. Recursive-Descent Parser"]
    PARSE --> AST["BCPL AST"]
    AST --> SEMA["3. Semantic Analyzer"]
    SEMA --> BC["4a. Word-Memory Bytecode VM"]
    SEMA --> C99["4b. C99 Backend (--emit-c)"]
```

- **Word-Addressed Memory (`src/vm.rs`)**: BCPL is typeless (everything is a 64-bit word `i64`; strings live in a string table indexed by word handle). `VEC n` allocates `n + 1` words on `mem: Vec<i64>` and returns its base word address. `v!i` reads `mem[v + i]`; `v!i := x` writes `mem[v + i] = x`; `@x` returns a word address for stack/global slots.
- **`mpc-rs` Integration (`src/lexer.rs`)**: Uses `mpc_parse_prefix` and `mpc_trivia(vec![mpc_line_comment("//"), mpc_block_comment("/*", "*/")])` directly from `../mpc-rs`.
