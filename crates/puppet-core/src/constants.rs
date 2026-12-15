//! File-wide numeric constants and expressions. Evaluation precedes slot validation.
mod number;

use puppet_parser::{
    Diagnostic, DiagnosticCode,
    ast::{Constant, Expression, Term},
    span::{Span, Spanned},
};

pub(super) use self::number::Number;
use crate::symbols::Symbols;

#[derive(Clone, Copy)]
enum State {
    Pending,
    Visiting,
    // A failed definition already has a diagnostic. Its uses must not repeat it.
    Done(Option<Number>),
}

#[derive(Default)]
pub(super) struct Constants(Vec<State>);

enum Work {
    Visit(usize, Span),
    Finish(usize),
}

impl Constants {
    pub fn resolve(
        definitions: &[&Constant],
        symbols: &Symbols,
        errors: &mut Vec<Diagnostic>,
    ) -> Self {
        let mut constants = Self(vec![State::Pending; definitions.len()]);
        let mut stack = Vec::new();
        for (index, definition) in definitions.iter().enumerate().rev() {
            stack.push(Work::Visit(index, definition.name.span));
        }
        while let Some(work) = stack.pop() {
            match work {
                Work::Visit(index, span) => match constants.0[index] {
                    State::Pending => {
                        constants.0[index] = State::Visiting;
                        stack.push(Work::Finish(index));
                        stack.extend(dependencies(definitions[index], symbols));
                    }
                    State::Visiting => {
                        errors.push(cycle(span, &definitions[index].name));
                        constants.0[index] = State::Done(None);
                    }
                    State::Done(_) => {}
                },
                Work::Finish(index) => {
                    let definition = definitions[index];
                    let value = constants.evaluate(
                        &definition.name.inner,
                        &definition.value,
                        symbols,
                        errors,
                    );
                    constants.0[index] = State::Done(value);
                }
            }
        }
        constants
    }

    pub fn get(&self, index: usize) -> Option<Number> {
        match self.0[index] {
            State::Done(value) => value,
            _ => unreachable!("dependencies are visited before evaluation"),
        }
    }

    pub fn evaluate(
        &self,
        name: &str,
        expression: &Expression,
        symbols: &Symbols,
        errors: &mut Vec<Diagnostic>,
    ) -> Option<Number> {
        let mut stack = Vec::<Number>::new();
        for term in expression.terms() {
            let value = match &term.inner {
                Term::Number(text) => Number::parse(name, text, term.span, errors)?,
                Term::Name(id) => {
                    let index = symbols.resolve_constant(id, term.span, errors)?;
                    self.get(index)?
                }
                Term::Negate => stack.pop().unwrap().negate(term.span, errors)?,
                Term::Binary(op) => {
                    let right = stack.pop().unwrap();
                    let left = stack.pop().unwrap();
                    left.binary(*op, right, term.span, errors)?
                }
            };
            stack.push(value);
        }
        stack.pop()
    }
}

// Reverse the operands so a LIFO traversal visits references left to right.
fn dependencies<'a>(
    definition: &'a Constant,
    symbols: &'a Symbols,
) -> impl Iterator<Item = Work> + 'a {
    definition.value.terms().iter().rev().filter_map(|term| {
        let Term::Name(name) = &term.inner else {
            return None;
        };
        symbols
            .constant(name)
            .map(|index| Work::Visit(index, term.span))
    })
}

fn cycle(span: Span, name: &Spanned<String>) -> Diagnostic {
    Diagnostic::new(
        DiagnosticCode::InvalidValue,
        span,
        format!("Cyclic dependency on constant '{}'", name.inner),
    )
    .with_label("this use closes a cycle")
    .with_related(name.span, "constant declared here")
    .with_help("Remove the circular dependency between constant definitions.")
}
