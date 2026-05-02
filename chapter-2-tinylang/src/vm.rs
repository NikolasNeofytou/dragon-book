//! A simple register-style VM that interprets three-address IR.
//!
//! No book section to read for this module — the VM exists so your IR is
//! observable end-to-end. Think of slots as an infinite-register machine.

use crate::ir::Instruction;
use std::collections::HashMap;

pub struct VM {
    /// Slot-indexed register file. Sparse — we only allocate entries that get
    /// written to.
    registers: HashMap<usize, i64>,
    /// Captured stdout. Easier to test than real stdout.
    pub output: Vec<i64>,
}

impl VM {
    pub fn new() -> Self {
        Self {
            registers: HashMap::new(),
            output: Vec::new(),
        }
    }

    /// Read a slot. Panics if the slot has never been written.
    fn get(&self, slot: usize) -> i64 {
        *self
            .registers
            .get(&slot)
            .unwrap_or_else(|| panic!("read from uninitialized slot {slot}"))
    }

    /// TODO 9: Execute the instruction stream.
    ///
    /// For each instruction in `instructions`, dispatch on the variant:
    /// - `LoadImm { dst, value }` → write `value` to slot `dst`.
    /// - `Move { dst, src }`      → copy `get(src)` into slot `dst`.
    /// - `Add`/`Sub`/`Mul`/`Div`  → write the appropriate arithmetic result
    ///   into `dst`.
    /// - `Print { src }`          → push `get(src)` onto `self.output`.
    ///
    /// Division by zero may panic — that's fine for this chapter.
    ///
    /// Unlocks: `end_to_end_tests::arithmetic`,
    /// `end_to_end_tests::variables`, `end_to_end_tests::phase_1_redemption`.
    pub fn run(&mut self, instructions: &[Instruction]) {
        let _ = instructions;
        todo!("TODO 9: implement the VM dispatch loop")
    }
}

impl Default for VM {
    fn default() -> Self {
        Self::new()
    }
}
