# Developer Guide — BCPL Compiler (`bcpl-compiler` / `bcplc`)

This guide covers the repository layout, word-memory VM architecture, CLI usage, `mpc-rs` integration, and web/text-browser testing for the **1967 BCPL compiler**.

## 1. Prerequisites & Layout

- **Rust**: `rustc` / `cargo` (`edition = "2021"`, MSRV `1.70+`)
- **Path Dependency**: [`../mpc-rs`](../mpc-rs) (`micro-parser-combinators-rust`)
- **Optional C99 Compiler**: `cc` (`gcc` or `clang`) for compiling `--emit-c` output with `-std=c99`

```text
bcpl-compiler/
├── Cargo.toml                   # Path dependency on ../mpc-rs (zero external crates)
├── docs/                        # SDLC, SRS, SDD, TDD, Agile, COCOMO, Developer Guide
├── examples/                    # factorial.b, vectors.b, switchon.b
├── site/                        # HTML 1.0–5.0, cocomo.html (USD), index.wml (WAP 1.1)
├── src/
│   ├── error.rs                 # Span (1-based line:col) & BcplError
│   ├── lexer.rs                 # mpc-rs lexer (mpc_parse_prefix + mpc_trivia)
│   ├── ast.rs                   # Program, Decl, CaseArm, Stmt, LValue, Expr
│   ├── parser.rs                # Recursive-descent parser (LET/AND, VALOF, SWITCHON, VEC)
│   ├── sema.rs                  # Lexical scope, arity, VALOF/RESULTIS & BREAK validator
│   ├── bytecode.rs              # Word-machine bytecode lowering
│   ├── vm.rs                    # Word-addressed VM (mem: Vec<i64>, strings, WRITEF)
│   ├── c_backend.rs             # Standalone C99 transpiler (--emit-c)
│   ├── lib.rs                   # Public compiler API
│   └── main.rs                  # bcplc CLI entrypoint
└── tests/bcpl_compiler_tests.rs # 8 unit + VM + cc -std=c99 equivalence tests
```

## 2. CLI Reference (`bcplc`)

```bash
bcplc <file.b> [--tokens] [--ast] [--emit-bc] [--emit-c] [--run]
```

- `--tokens`: Print `mpc-rs` lexed tokens with `line:col` spans.
- `--ast`: Print the parsed BCPL AST.
- `--emit-bc`: Disassemble word-machine bytecode (`Op`).
- `--emit-c`: Emit standalone C99 source (`bcpl_word_t`).
- `--run`: Execute on the word-memory VM (default if no flag is given).

### Build, Test, Man Page & Native C99 Check
```bash
cargo test
cargo doc --no-deps
cp docs/bcplc.1 /usr/local/share/man/man1/bcplc.1 && chmod 644 /usr/local/share/man/man1/bcplc.1
man bcplc
cargo run -- examples/factorial.b --run
cargo run -- examples/vectors.b --run
cargo run -- examples/switchon.b --run
cargo run --quiet -- examples/factorial.b --emit-c > /tmp/bcpl_fact.c
cc -std=c99 -O2 /tmp/bcpl_fact.c -o /tmp/bcpl_fact && /tmp/bcpl_fact
```

## 3. Word-Addressed VM & `mpc-rs` Integration Notes
- **Word Memory**: Every BCPL value is a 64-bit word (`i64`). `VEC n` allocates `n + 1` words on `Vm::mem` and returns the base word address. `v!i` reads `mem[v + i]`, `v!i := x` stores `mem[v + i]`, and `@x` yields a variable's word address.
- **`mpc-rs` (`#1`–`#13`)**: `src/lexer.rs` uses `mpc_parse_prefix`, `mpc_trivia`, `mpc_line_comment("//")`, and `mpc_block_comment("/*", "*/")`. With `#8`–`#13` now available in `../mpc-rs`, future refactors can also adopt `mpc_ikeyword`, `mpc_string_lit_with('"', '*')`, `mpc_parse_input`, `mpc_expect`, `PrattParser`, and `mpc_uint` / `mpc_radix`.

## 4. Web, Legacy Protocols & Text-Browser Verification
The `site/` portal supports HTML5 (`index.html`), COCOMO (`cocomo.html`, USD-only), HTML 4.01 (`html4.html`), HTML 3.2 (`html3.html`), HTML 2.0 (`html2.html`), HTML 1.0 (`html1.html`), and WAP 1.1 (`index.wml`):

```bash
for f in site/index.html site/cocomo.html site/html4.html site/html3.html site/html2.html site/html1.html; do
  lynx -dump -nolist -width=80 "$f" | head -n 5
  links -dump -width 80 "$f" | head -n 5
  elinks -dump -dump-width 80 -no-references "$f" | head -n 5
  w3m -dump -cols 80 "$f" | head -n 5
done
python3 -c "import xml.etree.ElementTree as ET; ET.parse('site/index.wml')"
```
