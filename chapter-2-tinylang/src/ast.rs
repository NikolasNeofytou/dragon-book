//! Abstract syntax tree for TinyLang.
//!
//! Provided — you won't modify the AST shape.
//! See Dragon Book §2.5 (Syntax-Directed Translation).

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    Num(i64),
    Var(String),
    BinOp(BinOp, Box<Expr>, Box<Expr>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stmt {
    /// `int x;`
    Decl(String),
    /// `x = expr;`
    Assign(String, Expr),
    /// `print expr;`
    Print(Expr),
    /// `{ ... }`
    Block(Vec<Stmt>),
}
