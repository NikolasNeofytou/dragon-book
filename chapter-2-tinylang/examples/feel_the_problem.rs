//! Phase 1 — Feel the problem.
//!
//! Run this *before* reading Chapter 2:
//!
//!     cargo run --example feel_the_problem
//!
//! It's a deliberately broken "evaluator" for TinyLang built out of string
//! splits and a left-to-right scan. Watch what it gets wrong.
//!
//! When you finish all 9 TODOs, every input below will produce the correct
//! result via `tinylang::compile_and_run`.

fn naive_eval(source: &str) -> Result<i64, String> {
    // The "lexer": split on whitespace. Hilariously wrong, but instructive.
    let tokens: Vec<&str> = source.split_whitespace().collect();

    // The "parser": skip the leading '{' and assume one statement of the form
    //   print <expr> ;
    // where <expr> contains only numbers and `+ - * /` separated by spaces.
    let mut iter = tokens.iter();
    if iter.next().copied() != Some("{") {
        return Err("expected '{'".into());
    }
    if iter.next().copied() != Some("print") {
        return Err("expected 'print'".into());
    }

    // Collect tokens until the semicolon.
    let mut expr: Vec<&str> = Vec::new();
    for t in iter {
        if *t == ";" {
            break;
        }
        expr.push(t);
    }
    if expr.is_empty() {
        return Err("empty expression".into());
    }

    // Left-to-right evaluation, no precedence. This is the bug.
    let mut acc: i64 = expr[0].parse().map_err(|_| "not a number")?;
    let mut i = 1;
    while i < expr.len() {
        let op = expr[i];
        let n: i64 = expr
            .get(i + 1)
            .ok_or("expected operand")?
            .parse()
            .map_err(|_| "not a number")?;
        acc = match op {
            "+" => acc + n,
            "-" => acc - n,
            "*" => acc * n,
            "/" => acc / n,
            _ => return Err(format!("unknown op {op}")),
        };
        i += 2;
    }
    Ok(acc)
}

fn main() {
    let cases = [
        ("{ print 2 + 3 * 4 ; }", "expected 14 (precedence)"),
        ("{ print 100 - 1 - 1 ; }", "expected 98 (left associativity)"),
        ("{ print ( 2 + 3 ) * 4 ; }", "expected 20 (parentheses)"),
        ("{ int a ; a = 5 ; print a ; }", "expected 5 (variables)"),
    ];

    println!("=== Phase 1: a deliberately broken evaluator ===\n");
    for (src, note) in cases {
        let result = naive_eval(src);
        println!("input:    {src}");
        println!("note:     {note}");
        println!("got:      {result:?}\n");
    }

    println!("This 'evaluator' has no concept of operator precedence,");
    println!("parentheses, identifiers, or scopes. Chapter 2 walks through");
    println!("every piece it's missing — a real lexer, a recursive-descent");
    println!("parser, a symbol table, and a syntax-directed translator that");
    println!("emits intermediate code you can actually execute on a VM.");
    println!();
    println!("By the end of the project, `tinylang::compile_and_run` will");
    println!("produce the right answer for every input above. See the test");
    println!("`end_to_end_tests::phase_1_redemption` for proof.");
}
