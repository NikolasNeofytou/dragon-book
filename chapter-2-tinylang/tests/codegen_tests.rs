//! Tests for the codegen and symtab modules (TODOs 6, 7, 8).
//!
//! These exercise IR shape, not runtime behavior. The end-to-end tests
//! cover correctness once TODO 9 (the VM) is done.
//!
//! Run with: `cargo test --test codegen_tests`

use tinylang::codegen::codegen;
use tinylang::ir::Instruction;
use tinylang::lexer::tokenize;
use tinylang::parser::parse;

fn compile(s: &str) -> Vec<Instruction> {
    codegen(&parse(tokenize(s)))
}

#[test]
fn expressions_emit_three_address() {
    // Compiling `2 + 3` should produce roughly:
    //   LoadImm 2 -> t1
    //   LoadImm 3 -> t2
    //   Add t1 t2 -> t3
    //
    // We don't assert exact slot numbers (implementations may differ); we
    // assert the *kinds* and *counts* of instructions.
    let ir = compile("{ print 2 + 3; }");

    let n_load = ir
        .iter()
        .filter(|i| matches!(i, Instruction::LoadImm { .. }))
        .count();
    let n_add = ir
        .iter()
        .filter(|i| matches!(i, Instruction::Add { .. }))
        .count();
    let n_print = ir
        .iter()
        .filter(|i| matches!(i, Instruction::Print { .. }))
        .count();

    assert_eq!(n_load, 2, "expected two LoadImm for the literals");
    assert_eq!(n_add, 1, "expected one Add");
    assert_eq!(n_print, 1, "expected one Print");
}

#[test]
fn nested_expression_uses_temps() {
    // (1 + 2) * 3 should emit two arithmetic ops and three LoadImms.
    let ir = compile("{ print (1 + 2) * 3; }");

    let n_load = ir
        .iter()
        .filter(|i| matches!(i, Instruction::LoadImm { .. }))
        .count();
    let n_arith = ir
        .iter()
        .filter(|i| {
            matches!(
                i,
                Instruction::Add { .. }
                    | Instruction::Sub { .. }
                    | Instruction::Mul { .. }
                    | Instruction::Div { .. }
            )
        })
        .count();

    assert_eq!(n_load, 3);
    assert_eq!(n_arith, 2);
}

#[test]
fn declarations_emit_no_instruction() {
    // `int a;` on its own should produce no IR.
    let ir = compile("{ int a; }");
    assert!(ir.is_empty(), "expected no instructions, got {ir:?}");
}

#[test]
fn assignment_emits_move() {
    // `int a; a = 5;` → LoadImm 5 -> t; Move t -> slot_a
    let ir = compile("{ int a; a = 5; }");

    let n_load = ir
        .iter()
        .filter(|i| matches!(i, Instruction::LoadImm { .. }))
        .count();
    let n_move = ir
        .iter()
        .filter(|i| matches!(i, Instruction::Move { .. }))
        .count();

    assert_eq!(n_load, 1);
    assert_eq!(n_move, 1);
}

#[test]
fn scoping_inner_shadows_outer_compiles() {
    // The Phase 1 redemption scenario should at least compile cleanly.
    // (Correctness is verified in `end_to_end_tests::phase_1_redemption`
    // once TODO 9 is done.)
    let src = "{ int a; int b; a = 14; { int a; a = 99; b = a + 1; } print a + b; }";
    let ir = compile(src);
    let has_print = ir
        .iter()
        .any(|i| matches!(i, Instruction::Print { .. }));
    assert!(has_print, "expected at least one Print instruction");
}
