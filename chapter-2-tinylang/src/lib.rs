//! TinyLang — a small block-scoped expression language.
//!
//! Pipeline: source → tokens → AST → three-address IR → executed on a VM.
//!
//! See `README.md` for the full project narrative and `reading_guide.md` for
//! how this maps to Dragon Book Chapter 2.

pub mod ast;
pub mod codegen;
pub mod ir;
pub mod lexer;
pub mod parser;
pub mod symtab;
pub mod token;
pub mod vm;

/// Compile and run a TinyLang program. Returns the captured `print` output.
///
/// This stitches every phase you've built into a single call. Once all 9
/// TODOs are done, `compile_and_run` should produce correct output for any
/// program in the grammar described in `grammar.md`.
pub fn compile_and_run(source: &str) -> Vec<i64> {
    let tokens = lexer::tokenize(source);
    let ast = parser::parse(tokens);
    let ir = codegen::codegen(&ast);
    let mut vm = vm::VM::new();
    vm.run(&ir);
    vm.output
}
