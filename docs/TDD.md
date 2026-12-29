# Test-Driven Development (TDD) Specification — BCPL Compiler

- **Lexer (`mpc-rs`)**: `mpc_trivia` skipping `//` & `/* ... */`, `$( ... $)`, `*N`/`*T` escapes, `:=`, `->`, `!`, `@`.
- **Parser & Sema**: `VALOF`/`RESULTIS`, `VEC`, `SWITCHON`/`CASE`/`DEFAULT`, stray `RESULTIS` error, arity error.
- **VM & C99 Equivalence**: `examples/factorial.b`, `examples/vectors.b`, `examples/switchon.b` verified on both VM and `cc -std=c99 -O2`.

```bash
cargo test
cargo run -- examples/factorial.b --run
```
