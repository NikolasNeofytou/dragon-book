//! Tests for the parser module (TODOs 4, 5).
//!
//! Run with: `cargo test --test parser_tests`

use tinylang::ast::{BinOp, Expr, Stmt};
use tinylang::lexer::tokenize;
use tinylang::parser::parse;

fn parse_str(s: &str) -> Stmt {
    parse(tokenize(s))
}

fn bin(op: BinOp, l: Expr, r: Expr) -> Expr {
    Expr::BinOp(op, Box::new(l), Box::new(r))
}

#[test]
fn precedence() {
    // 2 + 3 * 4 should parse as 2 + (3 * 4)
    let ast = parse_str("{ print 2 + 3 * 4; }");
    let expected = Stmt::Block(vec![Stmt::Print(bin(
        BinOp::Add,
        Expr::Num(2),
        bin(BinOp::Mul, Expr::Num(3), Expr::Num(4)),
    ))]);
    assert_eq!(ast, expected);
}

#[test]
fn associativity() {
    // 100 - 1 - 1 should parse as (100 - 1) - 1, not 100 - (1 - 1)
    let ast = parse_str("{ print 100 - 1 - 1; }");
    let expected = Stmt::Block(vec![Stmt::Print(bin(
        BinOp::Sub,
        bin(BinOp::Sub, Expr::Num(100), Expr::Num(1)),
        Expr::Num(1),
    ))]);
    assert_eq!(ast, expected);
}

#[test]
fn parens() {
    let ast = parse_str("{ print (2 + 3) * 4; }");
    let expected = Stmt::Block(vec![Stmt::Print(bin(
        BinOp::Mul,
        bin(BinOp::Add, Expr::Num(2), Expr::Num(3)),
        Expr::Num(4),
    ))]);
    assert_eq!(ast, expected);
}

#[test]
fn blocks() {
    let ast = parse_str("{ int a; a = 5; }");
    let expected = Stmt::Block(vec![
        Stmt::Decl("a".into()),
        Stmt::Assign("a".into(), Expr::Num(5)),
    ]);
    assert_eq!(ast, expected);
}

#[test]
fn nested_blocks() {
    let ast = parse_str("{ int a; { int a; } }");
    let expected = Stmt::Block(vec![
        Stmt::Decl("a".into()),
        Stmt::Block(vec![Stmt::Decl("a".into())]),
    ]);
    assert_eq!(ast, expected);
}

#[test]
fn print_complex_expr() {
    let ast = parse_str("{ print (1 + 2) * (3 - 4); }");
    let expected = Stmt::Block(vec![Stmt::Print(bin(
        BinOp::Mul,
        bin(BinOp::Add, Expr::Num(1), Expr::Num(2)),
        bin(BinOp::Sub, Expr::Num(3), Expr::Num(4)),
    ))]);
    assert_eq!(ast, expected);
}
