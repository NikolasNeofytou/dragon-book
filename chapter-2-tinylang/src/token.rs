//! Token types — the alphabet of TinyLang.
//!
//! This file is provided. You won't modify it.
//! See Dragon Book §2.6 (Lexical Analysis).

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Token {
    // Literals
    Num(i64),
    Ident(String),

    // Keywords
    Int,
    Print,

    // Operators
    Plus,
    Minus,
    Star,
    Slash,
    Assign, // =

    // Punctuation
    LParen,
    RParen,
    LBrace,
    RBrace,
    Semi,

    // End of input
    Eof,
}
