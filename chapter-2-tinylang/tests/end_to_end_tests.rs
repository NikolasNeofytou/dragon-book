//! End-to-end tests — full pipeline (TODO 9 closes the loop).
//!
//! Run with: `cargo test --test end_to_end_tests`

use tinylang::compile_and_run;

#[test]
fn arithmetic() {
    assert_eq!(compile_and_run("{ print 2 + 3 * 4; }"), vec![14]);
    assert_eq!(compile_and_run("{ print 100 - 1 - 1; }"), vec![98]);
    assert_eq!(compile_and_run("{ print (2 + 3) * 4; }"), vec![20]);
    assert_eq!(compile_and_run("{ print 20 / 4 / 5; }"), vec![1]);
}

#[test]
fn variables() {
    assert_eq!(compile_and_run("{ int a; a = 5; print a; }"), vec![5]);
    assert_eq!(
        compile_and_run("{ int a; int b; a = 7; b = a * 6; print b; }"),
        vec![42]
    );
}

#[test]
fn multiple_prints() {
    let src = "{ int x; x = 1; print x; x = 2; print x; x = 3; print x; }";
    assert_eq!(compile_and_run(src), vec![1, 2, 3]);
}

/// Phase 1 redemption — every input the broken evaluator got wrong, now correct.
#[test]
fn phase_1_redemption() {
    // precedence
    assert_eq!(compile_and_run("{ print 2 + 3 * 4; }"), vec![14]);
    // parentheses
    assert_eq!(compile_and_run("{ print (2 + 3) * 4; }"), vec![20]);
    // variables
    assert_eq!(compile_and_run("{ int a; a = 5; print a; }"), vec![5]);
    // nested scopes — inner `a` shadows outer `a`
    let src = "{ int a; int b; a = 14; { int a; a = 99; b = a + 1; } print a + b; }";
    assert_eq!(compile_and_run(src), vec![114]);
}
