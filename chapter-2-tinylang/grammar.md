# TinyLang Grammar

The grammar your parser will implement. Already factored to be LL(1) — every
production can be chosen by looking at one token.

```text
program    → block
block      → '{' stmts '}'
stmts      → stmt stmts | ε
stmt       → decl | assign | print | block
decl       → 'int' IDENT ';'
assign     → IDENT '=' expr ';'
print      → 'print' expr ';'
expr       → term (('+'|'-') term)*
term       → factor (('*'|'/') factor)*
factor     → NUM | IDENT | '(' expr ')'
```

## Notes on the design

**Why three precedence levels (`expr`, `term`, `factor`)?**
Each level binds *tighter* than the one above. `expr` handles `+`/`-`, `term`
handles `*`/`/`, `factor` handles atoms. By the time `parse_expr` calls
`parse_term`, multiplication has already grouped — so `2 + 3 * 4` parses as
`2 + (3 * 4)` without any precedence-climbing tricks.

**Why `(... operator term)*` and not right-recursion?**
A naive right-recursive grammar (`term → factor op term`) right-associates,
which is wrong for `-` and `/`. The Kleene-star form lets you build the AST
left-associatively in a `loop`.

**Why a single outer `block`?**
TinyLang programs are always one big block. This keeps the entry point simple
and matches the chapter's "translate one block at a time" framing in §2.7.

## Examples that should parse

```
{ print 1 + 2; }

{ int a; a = 5; print a; }

{ int x; int y;
  x = 2 + 3 * 4;
  y = (x - 1) * 2;
  print x;
  print y;
}

{ int a;
  { int a; a = 99; }
  print a;
}
```

## Examples that should NOT parse

These are out of scope for Chapter 2 — note the parse error in your head and
move on.

```
print 1;          // top-level statement, no enclosing block
int a = 5;        // declaration with initializer
{ if (x) ... }    // no control flow
{ a + b; }        // bare expression statement
```
