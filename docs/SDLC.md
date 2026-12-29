# Software Development Life Cycle (SDLC) — BCPL Compiler (`bcpl-compiler`)

1. **Requirements Analysis** ([`SRS.md`](SRS.md), [`AGILE-SPRINTS.md`](AGILE-SPRINTS.md)): Define Martin Richards' 1967 BCPL subset (`LET`, `AND`, `BE`, `VALOF`/`RESULTIS`, `VEC`, `v!i`, `!p`, `@x`, `SWITCHON`/`CASE`/`DEFAULT`, `TEST`/`THEN`/`OR`, `FOR ... TO ... BY ... DO`, `WRITEN`, `WRITES`, `WRITEF`, `NEWLINE`).
2. **System & Software Design** ([`SDD.md`](SDD.md)): 5-stage pipeline using `mpc-rs` (`mpc_parse_prefix`, `mpc_trivia`, `mpc_line_comment`, `mpc_block_comment`), word-addressed VM (`mem: Vec<i64>`), and C99 transpiler.
3. **Iterative Agile Implementation** (Sprints 1–4): TDD Red-Green-Refactor cycles.
4. **Testing & QA** ([`TDD.md`](TDD.md), `tests/bcpl_compiler_tests.rs`): Unit + VM + `cc -std=c99` equivalence tests.
5. **Release & CI/CD**: Automated GitHub Actions `cargo test`, Rustdoc, and HTML 1–5 + WML GitHub Pages deployment.
6. **Maintenance**: Traceability against SRS requirements `FR-01`–`FR-16`.
