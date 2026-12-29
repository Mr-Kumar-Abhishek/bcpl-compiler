# Developer Guide — BCPL Compiler (`bcpl-compiler` / `bcplc`)

- **Path Dependency**: `../mpc-rs` (`micro-parser-combinators-rust` using `mpc_parse_prefix`, `mpc_trivia`, `mpc_line_comment`, `mpc_block_comment`).
- **Build & Test**:
  ```bash
  cargo test
  cargo doc --no-deps
  cargo run -- examples/factorial.b --run
  cargo run -- examples/vectors.b --run
  cargo run -- examples/switchon.b --run
  ```
- **Native C99 Check**:
  ```bash
  cargo run --quiet -- examples/factorial.b --emit-c > /tmp/bcpl_fact.c
  cc -std=c99 -O2 /tmp/bcpl_fact.c -o /tmp/bcpl_fact && /tmp/bcpl_fact
  ```
