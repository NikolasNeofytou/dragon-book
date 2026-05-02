<sub>[← back to Dragon Book](../README.md)</sub>

<div align="center">

<img src="assets/banner.svg" alt="TinyLang — Dragon Book Ch. 2 in Rust" width="100%"/>

</div>

# TinyLang
<sub>Dragon Book · Chapter 2 · *A Simple Syntax-Directed Translator*</sub>

A small block-scoped expression language with a working compiler and VM,
built phase-by-phase as I work through Chapter 2 of *Compilers: Principles,
Techniques, and Tools* (Aho, Lam, Sethi, Ullman — 2nd edition).

> The chapter teaches a four-stage pipeline — lexer, parser, symbol table,
> three-address code generator. This repo turns that pipeline into a real
> Rust crate with 21 tests. There are 9 numbered TODOs, scaffolded in order;
> each unlocks a slice of the test suite. By the time the last TODO turns
> green, you can compile and execute programs like
> `{ int a; int b; a = 14; { int a; a = 99; b = a + 1; } print a + b; }`
> and watch them print `114`.

## The pipeline

```
source ──► [lexer] ──► tokens ──► [parser] ──► AST ──► [codegen] ──► IR ──► [vm] ──► output
            §2.6                   §2.4-2.5            §2.7-2.8                       (runtime)
```

Each box is a Rust module. Each arrow is a TODO transition.

## Project layout

```
chapter-2-tinylang/
├── Cargo.toml
├── README.md                  ← you are here
├── reading_guide.md           ← what to study in Ch. 2 and where it lands
├── grammar.md                 ← LL(1) grammar your parser implements
├── assets/banner.svg
├── src/
│   ├── lib.rs                 ← compile_and_run(): the full pipeline
│   ├── token.rs               ← provided
│   ├── lexer.rs               ← TODOs 1, 2, 3
│   ├── ast.rs                 ← provided
│   ├── parser.rs              ← TODOs 4, 5
│   ├── symtab.rs              ← TODO 6
│   ├── ir.rs                  ← provided (three-address Instruction enum)
│   ├── codegen.rs             ← TODOs 7, 8
│   └── vm.rs                  ← TODO 9
├── tests/
│   ├── lexer_tests.rs
│   ├── parser_tests.rs
│   ├── codegen_tests.rs
│   └── end_to_end_tests.rs
└── examples/
    └── feel_the_problem.rs    ← run this BEFORE reading the chapter
```

## Pedagogy: pain → theory → construction

### 1. Feel the problem (before reading)

```
cargo run --example feel_the_problem
```

A deliberately broken evaluator built from string splits and a left-to-right
scan. It returns `20` for `2 + 3 * 4`, crashes on parens, and has no concept
of variables. Watch it fail, then read the chapter knowing exactly what each
section is fixing.

### 2. Read the chapter (guided)

See [`reading_guide.md`](./reading_guide.md). It maps Phase-1 failures to
sections of the book, then to the modules where you'll fix each one — plus
which sections to deprioritize so you don't lose a weekend on FIRST/FOLLOW
tables that Ch. 4 covers anyway.

### 3. Build (after reading)

Work through the TODOs in order. Run tests after each:

```
cargo test
```

Tests run from day one — every unfilled TODO panics with `todo!()`, so the
test infrastructure works before you've written a line of compiler logic.
Each test class is labeled with which TODOs unlock it.

## TODO checklist

| # | Module | What you implement | Unlocks |
|---|---|---|---|
| 1 | `lexer.rs` | `Lexer::new` — character cursor | scaffolding compiles |
| 2 | `lexer.rs` | `next_token`: numbers and single-char tokens | `lexer_tests::arithmetic`, `punctuation` |
| 3 | `lexer.rs` | identifiers + keywords (`int`, `print`) | `lexer_tests::keywords`, `full_program` |
| 4 | `parser.rs` | `parse_expr`/`term`/`factor` with precedence | `parser_tests::precedence`, `associativity`, `parens` |
| 5 | `parser.rs` | blocks, decls, assigns, prints | `parser_tests::blocks`, `nested_blocks` |
| 6 | `symtab.rs` | nested scope stack with shadowing | codegen tests gain access to variables |
| 7 | `codegen.rs` | `gen_expr` → three-address IR | `codegen_tests::expressions_emit_three_address` |
| 8 | `codegen.rs` | `gen_stmt`: declarations, assignments, blocks | `codegen_tests::scoping_inner_shadows_outer_compiles` |
| 9 | `vm.rs` | dispatch loop for the IR | `end_to_end_tests::*` (all green) |

## Module map

| File | Purpose | Chapter sections |
|------|---------|-----------------|
| `token.rs` | The alphabet (provided) | §2.6 |
| `lexer.rs` | Source → tokens | §2.6 |
| `ast.rs` | The tree types (provided) | §2.5, §2.8.2 |
| `parser.rs` | Recursive-descent parser with semantic precedence | §2.4, §2.5 |
| `symtab.rs` | Nested-scope symbol table | §2.7 |
| `ir.rs` | Three-address instruction enum (provided) | §2.8.4, §6.2 |
| `codegen.rs` | AST → three-address IR | §2.8 |
| `vm.rs` | Slot-register interpreter for the IR | (no book section — runtime) |

## Quick start

From inside this chapter directory:

```bash
# 1. Run the broken evaluator and see what's wrong.
cargo run --example feel_the_problem

# 2. Run all tests — everything fails with todo!() panics. Good. The infra works.
cargo test

# 3. Open src/lexer.rs, find TODO 1, fill it in.
# 4. cargo test --test lexer_tests
# 5. Repeat through TODO 9.
```

Or from the workspace root (`dragon-book/`):

```bash
cargo run -p tinylang --example feel_the_problem
cargo test -p tinylang
```

## Sample program (works once all 9 TODOs are done)

```
{
  int a; int b;
  a = 14;
  { int a; a = 99; b = a + 1; }   // inner 'a' shadows outer
  print a + b;                     // → 114
}
```

## Rules of engagement

- The skeleton has zero solutions and zero encoded hints. Every TODO has a
  *what* (the goal) and never a *how* (the implementation). Look at the book
  before guessing.
- All public types, function signatures, and tests are fixed. You only fill
  in function bodies.
- If you change a test, you're cheating. (You can add new ones.)

## License

MIT.
