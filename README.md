# BCPL Compiler (`bcplc`)

A pure-Rust compiler, word-addressed stack VM, and standalone C99 backend for Martin Richards' **1967 BCPL (Basic Combined Programming Language)**, powered by [`micro-parser-combinators-rust`](../mpc-rs) (`mpc-rs`) using `mpc_parse_prefix`, `mpc_trivia`, `mpc_line_comment`, and `mpc_block_comment`.

## Features
- **Typeless Word Machine**: All values are 64-bit words; `VEC n` allocates contiguous words, `v!i` / `!p` indirection, and `@x` address-of.
- **Classic BCPL Syntax**: `LET ... AND ...`, `BE`, `VALOF $( ... RESULTIS e $)`, `SWITCHON ... INTO $( CASE k: ... DEFAULT: ... $)`, `TEST ... THEN ... OR`, `FOR i = a TO b [BY s] DO`, `WRITEN`, `WRITES`, `WRITEF` (`%N`, `%S`, `%C`), `NEWLINE`.
- **Dual Backends**: Word-memory stack VM (`--run`, `--emit-bc`) and C99 transpiler (`--emit-c`).

## Build, Test & Run
```bash
cargo test
cargo run -- examples/factorial.b --run
cargo run -- examples/vectors.b --run
cargo run -- examples/switchon.b --run
```

## Live Site & Engineering Documentation
- **GitHub Pages**: [https://mr-kumar-abhishek.github.io/bcpl-compiler/](https://mr-kumar-abhishek.github.io/bcpl-compiler/) ([COCOMO USD](https://mr-kumar-abhishek.github.io/bcpl-compiler/cocomo.html) · HTML 1.0–5.0 · WAP 1.1 WML)
- [Developer Guide](docs/DEVELOPER-GUIDE.md) · [Man Page (`bcplc.1`)](docs/bcplc.1)
- [SDLC](docs/SDLC.md) · [SRS (IEEE 830)](docs/SRS.md) · [SDD (IEEE 1016)](docs/SDD.md) · [TDD](docs/TDD.md) · [Agile Sprints](docs/AGILE-SPRINTS.md) · [COCOMO II.2000 (USD)](docs/COCOMO-2000-REPORT.md)
