//! Syntax and source diagnostics for a single Puppet document.

pub mod ast;
mod diagnostics;
mod expression;
mod lexer;
mod parser;
pub mod span;

pub use ast::Document;
pub use diagnostics::{
    Diagnostic, DiagnosticCode, Severity, write_diagnostics, write_diagnostics as write_errors,
    write_error,
};
use span::{SourceId, Span};

pub fn parse(source: &str) -> Result<Document, Vec<Diagnostic>> {
    parse_source(SourceId(0), source)
}

pub fn parse_source(id: SourceId, source: &str) -> Result<Document, Vec<Diagnostic>> {
    let tokens = lexer::lex(id, source)?;
    let eof = Span {
        context: id,
        start: source.len(),
        end: source.len(),
    };
    parser::parse_tokens(&tokens, eof)
}
