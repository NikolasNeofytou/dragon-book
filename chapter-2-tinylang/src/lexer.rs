//! Lexical analysis — source string → token stream.
//!
//! Read Dragon Book §2.6 before working on this module.
//! §2.6.3 ("A lexical analyzer") is the direct model.

use crate::token::Token;

pub struct Lexer<'a> {
    source: &'a str,
    chars: std::str::Chars<'a>,
    peeked: Option<char>,
}

impl<'a> Lexer<'a> {
    /// Create a new lexer over `source`.
    ///
    /// TODO 1: Initialize the lexer fields.
    ///
    /// What you need:
    /// - A way to look at the current character without consuming it,
    ///   so that `peek()` and `advance()` (provided below) work correctly.
    /// - A way to walk the source string one character at a time.
    ///
    /// How you wire `chars` and `peeked` together is your call —
    /// any design that makes `peek()` return the *current, not-yet-consumed*
    /// character is fine.
    ///
    /// Unlocks: nothing on its own — but lets the rest of the module compile
    /// so the test files can be built from day one.
    pub fn new(source: &'a str) -> Self {
        let _ = source;
        todo!("TODO 1: initialize Lexer fields")
    }

    /// Consume and return the current character.
    fn advance(&mut self) -> Option<char> {
        let c = self.peeked;
        self.peeked = self.chars.next();
        c
    }

    /// Look at the current character without consuming it.
    fn peek(&self) -> Option<char> {
        self.peeked
    }

    /// Skip whitespace.
    fn skip_whitespace(&mut self) {
        while let Some(c) = self.peek() {
            if c.is_whitespace() {
                self.advance();
            } else {
                break;
            }
        }
    }

    /// Read the next token from the input.
    ///
    /// Returns `Token::Eof` once the input is exhausted, and continues to
    /// return `Token::Eof` thereafter.
    ///
    /// TODO 2: Recognize numbers and the single-char tokens
    /// `+ - * / ( ) { } ; =`.
    ///
    /// What to do:
    /// - Skip whitespace first.
    /// - On end-of-input → `Token::Eof`.
    /// - On a digit → consume contiguous digits, parse as i64, return `Token::Num`.
    /// - On a recognized punctuation/operator char → consume one char, return
    ///   the matching `Token` variant.
    /// - On any other character → `panic!("unexpected character: {c}")`.
    ///
    /// Unlocks: `lexer_tests::arithmetic`, `lexer_tests::punctuation`.
    ///
    /// TODO 3: Recognize identifiers and keywords.
    ///
    /// What to add:
    /// - On an alphabetic char or `_` → consume an identifier consisting of
    ///   letters, digits, and underscores.
    /// - Map the identifier text to a keyword (`int`, `print`) where applicable;
    ///   otherwise return `Token::Ident(name)`.
    ///
    /// Unlocks: `lexer_tests::keywords`, `lexer_tests::full_program`.
    pub fn next_token(&mut self) -> Token {
        todo!("TODOs 2 & 3: implement token recognition")
    }
}

/// Convenience: tokenize an entire input into a `Vec<Token>`, terminated by `Eof`.
pub fn tokenize(source: &str) -> Vec<Token> {
    let mut lex = Lexer::new(source);
    let mut tokens = Vec::new();
    loop {
        let tok = lex.next_token();
        let done = matches!(tok, Token::Eof);
        tokens.push(tok);
        if done {
            break;
        }
    }
    tokens
}
