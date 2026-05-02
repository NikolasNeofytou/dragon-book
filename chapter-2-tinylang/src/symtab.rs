//! Symbol table with nested scopes.
//!
//! Read Dragon Book §2.7 ("Symbol Tables") before working on this module.
//! The book describes a chain of hash tables — that's exactly the model here.

use std::collections::HashMap;

/// Each variable gets a unique slot index, used by codegen and the VM.
pub type Slot = usize;

pub struct SymbolTable {
    /// Stack of scopes; the last entry is the innermost scope.
    scopes: Vec<HashMap<String, Slot>>,
    /// Monotonically increasing slot counter — never reused, so codegen can
    /// trust slot indices for the lifetime of compilation.
    next_slot: Slot,
}

impl SymbolTable {
    pub fn new() -> Self {
        Self {
            scopes: Vec::new(),
            next_slot: 0,
        }
    }

    /// TODO 6: Implement scope management and lookup.
    ///
    /// Methods to fill in:
    ///
    /// - `enter_scope`: push a new empty scope onto the stack.
    /// - `exit_scope`:  pop the innermost scope. Panic if the stack is empty
    ///                  (that's a compiler bug, not a user error).
    /// - `declare(name)`: allocate a fresh slot from `next_slot`, insert the
    ///                  binding into the *innermost* scope, return the slot.
    ///                  Re-declaring a name in the *same* scope is an error
    ///                  (panic). Shadowing in a *nested* scope is fine.
    /// - `lookup(name)`:  search scopes from innermost to outermost; return
    ///                  `Some(slot)` on the first hit, `None` if undeclared.
    ///
    /// The interaction between `declare` and `lookup` is the whole point of
    /// the chapter — make sure shadowing works the way the book describes.
    ///
    /// Unlocks: codegen tests for variables and scoping.
    pub fn enter_scope(&mut self) {
        todo!("TODO 6: push a new scope")
    }

    pub fn exit_scope(&mut self) {
        todo!("TODO 6: pop the innermost scope")
    }

    pub fn declare(&mut self, name: &str) -> Slot {
        let _ = name;
        todo!("TODO 6: allocate slot, insert into innermost scope, return slot")
    }

    pub fn lookup(&self, name: &str) -> Option<Slot> {
        let _ = name;
        todo!("TODO 6: search scopes innermost → outermost")
    }
}

impl Default for SymbolTable {
    fn default() -> Self {
        Self::new()
    }
}
