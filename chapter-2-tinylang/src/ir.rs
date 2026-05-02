//! Three-address intermediate representation.
//!
//! Provided — you won't modify the IR shape.
//! See Dragon Book §2.8.4 ("Generating three-address code")
//! and §6.2 for the deeper treatment.
//!
//! Each `Instruction` is a single three-address operation. Temporaries and
//! variables share a flat slot space — see `SymbolTable`.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instruction {
    /// dst = constant
    LoadImm { dst: usize, value: i64 },
    /// dst = src
    Move { dst: usize, src: usize },
    /// dst = a + b
    Add { dst: usize, a: usize, b: usize },
    /// dst = a - b
    Sub { dst: usize, a: usize, b: usize },
    /// dst = a * b
    Mul { dst: usize, a: usize, b: usize },
    /// dst = a / b
    Div { dst: usize, a: usize, b: usize },
    /// stdout <- src
    Print { src: usize },
}
