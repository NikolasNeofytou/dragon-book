//! AST → three-address IR.
//!
//! Read Dragon Book §2.8 before working on this module.
//! §2.8.4 ("Generating three-address code") is the direct model.

use crate::ast::{BinOp, Expr, Stmt};
use crate::ir::Instruction;
use crate::symtab::{Slot, SymbolTable};

pub struct CodeGen {
    pub instructions: Vec<Instruction>,
    pub symtab: SymbolTable,
    /// Slot allocator for *temporaries*. We carve them out of a high range
    /// (starting at 1024) so they can never collide with declared variables
    /// in the tests provided.
    next_temp: Slot,
}

impl CodeGen {
    pub fn new() -> Self {
        Self {
            instructions: Vec::new(),
            symtab: SymbolTable::new(),
            next_temp: 0,
        }
    }

    /// Allocate a fresh temporary slot, distinct from any declared variable.
    fn fresh_temp(&mut self) -> Slot {
        let t = 1024 + self.next_temp;
        self.next_temp += 1;
        t
    }

    /// TODO 7: Generate code for an expression. Return the slot holding the result.
    ///
    /// Handle each `Expr` variant:
    /// - `Num(n)`: allocate a fresh temp, emit `LoadImm { dst, value: n }`,
    ///   return the temp.
    /// - `Var(name)`: look up the variable in `self.symtab`; return its slot.
    ///   On a miss, panic with `undeclared variable: {name}`.
    /// - `BinOp(op, l, r)`: recurse into `l` and `r` to get their result slots,
    ///   allocate a fresh temp, emit the matching `Add`/`Sub`/`Mul`/`Div`
    ///   instruction, return the temp.
    ///
    /// Order of evaluation matters: emit code for `l` *before* `r`, since the
    /// VM executes instructions top-to-bottom and the test suite assumes
    /// left-to-right evaluation.
    ///
    /// Unlocks: `codegen_tests::expressions_emit_three_address`.
    pub fn gen_expr(&mut self, expr: &Expr) -> Slot {
        let _ = expr;
        todo!("TODO 7: emit three-address code for expressions")
    }

    /// TODO 8: Generate code for a statement.
    ///
    /// Handle each `Stmt` variant:
    /// - `Decl(name)`: tell the symtab to allocate a slot for `name`. No
    ///   instruction is emitted — slots are zero-initialized lazily by
    ///   the first assignment, but be aware reading a slot before assigning
    ///   to it will panic in the VM.
    /// - `Assign(name, e)`: gen code for `e` to get a result slot, look up
    ///   `name`'s slot, emit `Move { dst: name_slot, src: result_slot }`.
    /// - `Print(e)`: gen code for `e`, emit `Print { src: result_slot }`.
    /// - `Block(stmts)`: enter a new scope, gen each statement in order,
    ///   exit the scope. This is what makes nested-block shadowing work.
    ///
    /// Unlocks: `codegen_tests::scoping_inner_shadows_outer`,
    /// `end_to_end_tests::*` (once TODO 9 is done).
    pub fn gen_stmt(&mut self, stmt: &Stmt) {
        let _ = stmt;
        todo!("TODO 8: emit three-address code for statements")
    }
}

impl Default for CodeGen {
    fn default() -> Self {
        Self::new()
    }
}

/// Top-level entry: compile a parsed program into a flat instruction list.
pub fn codegen(program: &Stmt) -> Vec<Instruction> {
    let mut cg = CodeGen::new();
    cg.gen_stmt(program);
    cg.instructions
}
