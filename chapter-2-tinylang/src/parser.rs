//! Recursive-descent parser — token stream → AST.
//!
//! Read Dragon Book §2.4 (recursive descent) and §2.5 (semantic actions)
//! before working on this module.
//!
//! Grammar (LL(1), already factored for you):
//!
//! ```text
//!     program    → block
//!     block      → '{' stmts '}'
//!     stmts      → stmt stmts | ε
//!     stmt       → decl | assign | print | block
//!     decl       → 'int' IDENT ';'
//!     assign     → IDENT '=' expr ';'
//!     print      → 'print' expr ';'
//!     expr       → term (('+'|'-') term)*
//!     term       → factor (('*'|'/') factor)*
//!     factor     → NUM | IDENT | '(' expr ')'
//! ```

use crate::ast::{BinOp, Expr, Stmt};
use crate::token::Token;

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    fn peek(&self) -> &Token {
        &self.tokens[self.pos]
    }

    fn advance(&mut self) -> Token {
        let t = self.tokens[self.pos].clone();
        if !matches!(t, Token::Eof) {
            self.pos += 1;
        }
        t
    }

    /// Consume a token if it matches `expected` (by variant), else panic.
    fn expect(&mut self, expected: Token) {
        let actual = self.advance();
        if std::mem::discriminant(&actual) != std::mem::discriminant(&expected) {
            panic!("parse error: expected {:?}, got {:?}", expected, actual);
        }
    }

    /// Parse a full program (one outer block).
    pub fn parse(&mut self) -> Stmt {
        self.parse_block()
    }

    /// TODO 5: Parse a block and the statements inside it.
    ///
    /// `parse_block` should:
    /// - expect `LBrace`,
    /// - loop until `peek()` is `RBrace`, calling `parse_stmt` and collecting
    ///   the results,
    /// - expect `RBrace`,
    /// - return `Stmt::Block(stmts)`.
    ///
    /// `parse_stmt` should dispatch on `peek()`:
    /// - `Token::Int`    → `parse_decl`
    /// - `Token::Print`  → `parse_print`
    /// - `Token::LBrace` → `parse_block`
    /// - `Token::Ident`  → `parse_assign`
    /// - otherwise        → `panic!` with a message that includes the offending token.
    ///
    /// Implement the three statement helpers (`parse_decl`, `parse_assign`,
    /// `parse_print`) using `expect` and `advance`. Each ends with `Semi`.
    ///
    /// Unlocks: `parser_tests::blocks`, `parser_tests::nested_blocks`.
    fn parse_block(&mut self) -> Stmt {
        todo!("TODO 5: parse '{{' stmts '}}'")
    }

    fn parse_stmt(&mut self) -> Stmt {
        todo!("TODO 5: dispatch on peek() to the right statement parser")
    }

    fn parse_decl(&mut self) -> Stmt {
        todo!("TODO 5: 'int' IDENT ';'  → Stmt::Decl(name)")
    }

    fn parse_assign(&mut self) -> Stmt {
        todo!("TODO 5: IDENT '=' expr ';'  → Stmt::Assign(name, expr)")
    }

    fn parse_print(&mut self) -> Stmt {
        todo!("TODO 5: 'print' expr ';'  → Stmt::Print(expr)")
    }

    /// TODO 4: Parse expressions with correct precedence and associativity.
    ///
    /// The grammar is already factored: implement `parse_expr` → `parse_term` →
    /// `parse_factor` as three mutually-recursive functions, each looping while
    /// the appropriate operators appear at `peek()`.
    ///
    /// Watch out for associativity — both `+`/`-` and `*`/`/` are
    /// left-associative. The naive recursive style accidentally right-associates;
    /// the loop pattern fixes this by folding the *left* subtree at each step
    /// (i.e. `left = BinOp(op, left, right)`).
    ///
    /// `parse_factor` handles three cases: a number literal, an identifier
    /// (becomes `Expr::Var`), and a parenthesized expression.
    ///
    /// Unlocks: `parser_tests::precedence`, `parser_tests::associativity`,
    /// `parser_tests::parens`.
    fn parse_expr(&mut self) -> Expr {
        todo!("TODO 4: parse_expr — additive operators, left-associative")
    }

    fn parse_term(&mut self) -> Expr {
        todo!("TODO 4: parse_term — multiplicative operators, left-associative")
    }

    fn parse_factor(&mut self) -> Expr {
        todo!("TODO 4: parse_factor — NUM | IDENT | '(' expr ')'")
    }
}

pub fn parse(tokens: Vec<Token>) -> Stmt {
    Parser::new(tokens).parse()
}
