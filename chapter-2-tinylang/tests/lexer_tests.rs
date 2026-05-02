//! Tests for the lexer module (TODOs 1, 2, 3).
//!
//! Run with: `cargo test --test lexer_tests`

use tinylang::lexer::tokenize;
use tinylang::token::Token;

#[test]
fn arithmetic() {
    let toks = tokenize("1 + 2 * 3");
    assert_eq!(
        toks,
        vec![
            Token::Num(1),
            Token::Plus,
            Token::Num(2),
            Token::Star,
            Token::Num(3),
            Token::Eof,
        ]
    );
}

#[test]
fn punctuation() {
    let toks = tokenize("(){};=");
    assert_eq!(
        toks,
        vec![
            Token::LParen,
            Token::RParen,
            Token::LBrace,
            Token::RBrace,
            Token::Semi,
            Token::Assign,
            Token::Eof,
        ]
    );
}

#[test]
fn keywords() {
    let toks = tokenize("int print x");
    assert_eq!(
        toks,
        vec![
            Token::Int,
            Token::Print,
            Token::Ident("x".into()),
            Token::Eof,
        ]
    );
}

#[test]
fn full_program() {
    let toks = tokenize("{ int a; a = 5; print a; }");
    let expected = vec![
        Token::LBrace,
        Token::Int,
        Token::Ident("a".into()),
        Token::Semi,
        Token::Ident("a".into()),
        Token::Assign,
        Token::Num(5),
        Token::Semi,
        Token::Print,
        Token::Ident("a".into()),
        Token::Semi,
        Token::RBrace,
        Token::Eof,
    ];
    assert_eq!(toks, expected);
}

#[test]
fn empty_input_is_eof() {
    let toks = tokenize("");
    assert_eq!(toks, vec![Token::Eof]);
}

#[test]
fn whitespace_is_ignored() {
    let toks = tokenize("   \n\t  42  \n");
    assert_eq!(toks, vec![Token::Num(42), Token::Eof]);
}
