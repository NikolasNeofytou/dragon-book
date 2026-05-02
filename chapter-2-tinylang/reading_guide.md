# Reading Guide — Chapter 2

> Read this *after* `cargo run --example feel_the_problem` and *before* you start filling in TODOs.

You're about to read Aho/Lam/Sethi/Ullman Ch. 2 ("A Simple Syntax-Directed
Translator"). The chapter is a 70-page miniature compiler; this guide tells
you what to study carefully, what to skim, and where each section lands in
the codebase.

## Phase 1 → Phase 2 questions

After running the broken evaluator, hold these questions in your head while
reading:

1. **Why did `2 + 3 * 4` give `20`?** The chapter's answer is in §2.2.4
   (Associativity and Precedence) and §2.5 (Syntax-Directed Translation).
2. **Why did `(2 + 3) * 4` crash?** §2.4 (Parsing) — recursive descent
   handles parens for free; whitespace-splitting can't.
3. **Why did variables fail entirely?** §2.7 (Symbol Tables) — variables need
   a separate data structure that survives across statements.
4. **What's the smallest correct version of this thing?** That's the entire
   chapter. By §2.8 you'll have the full pipeline.

## Section-by-section guide

| § | Topic | Priority | Maps to |
|---|---|---|---|
| 2.1 | Introduction (compiler structure)        | **Skim** | n/a — background |
| 2.2 | Syntax definition (CFGs, parse trees)    | **Study** | `grammar.md`, `ast.rs` |
| 2.3 | Syntax-directed translation              | **Study** | `codegen.rs` (translation schemes) |
| 2.4 | Parsing                                  | **Study** | `parser.rs` (TODOs 4, 5) |
| 2.5 | A translator for simple expressions      | **Study** | `parser.rs` semantic actions |
| 2.6 | Lexical analysis                         | **Study** | `lexer.rs` (TODOs 1, 2, 3) |
| 2.7 | Symbol tables                            | **Study** | `symtab.rs` (TODO 6) |
| 2.8 | Intermediate code generation             | **Study** | `ir.rs`, `codegen.rs` (TODOs 7, 8) |
| 2.9 | Summary                                  | Skim | n/a |

### Sections you can deprioritize

- **§2.4.4 (Predictive Parsers, FIRST/FOLLOW)** — relevant background but you
  won't compute these tables by hand. Chapter 4 covers them properly.
- **§2.6.1 (Removal of White Space and Comments)** — useful as a sanity
  check, but our `skip_whitespace` is provided.
- **§2.8.1 ("Two Kinds of Intermediate Representations")** — interesting but
  philosophical. We've picked three-address code; you don't need the
  abstract-syntax-tree alternative for this project.

### Sections to read twice

- **§2.5.2 (Syntax-Directed Translation Schemes)** and **§2.5.3 (Implementing
  the Translation)** — these are the bridge between what the parser sees and
  what the codegen emits. The mental move "every grammar rule has a semantic
  action attached" is the entire point of the chapter.
- **§2.8.4 (Generating Three-Address Code)** — you'll re-read this when
  you're stuck on TODO 7.

## How sections connect to TODOs

```
§2.6  ─────►  TODOs 1, 2, 3   (Lexer)
§2.4  ─────►  TODOs 4, 5      (Parser)
§2.7  ─────►  TODO 6          (Symbol table)
§2.8  ─────►  TODOs 7, 8      (Codegen)
 (no §) ──►  TODO 9          (VM — your runtime)
```

## Suggested reading + coding rhythm

The chapter is dense. A pattern that works:

1. Read §2.6 → do TODOs 1, 2, 3 → make the lexer tests pass.
2. Read §2.2 + §2.4 + §2.5 → do TODOs 4, 5 → make the parser tests pass.
3. Read §2.7 → do TODO 6 → run the codegen tests (they'll start working
   for declarations and assignments).
4. Read §2.3 + §2.8 → do TODOs 7, 8 → all codegen tests pass.
5. Do TODO 9 (VM) → end-to-end tests pass → run `feel_the_problem` mentally
   on `compile_and_run` and verify every input now works.

Estimated effort: **10–15 hours** for the implementation, plus ~3 hours of
careful reading on top.
