//! File-wide numeric constants and expressions. Evaluation precedes slot validation.
mod number;

use puppet_parser::{
    Diagnostic, DiagnosticCode,
    ast::{Constant, Expression, Term},
    span::{Span, Spanned},
};

use self::number::Number;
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
        definitions: &[Spanned<Constant>],
        symbols: &Symbols,
        errors: &mut Vec<Diagnostic>,
    ) -> Self {
        let mut constants = Self(vec![State::Pending; definitions.len()]);
        let mut stack = Vec::new();
        for (root, definition) in definitions.iter().enumerate() {
            stack.push(Work::Visit(root, definition.name.span));
            while let Some(work) = stack.pop() {
                match work {
                    Work::Visit(index, span) => match constants.0[index] {
                        State::Pending => {
                            constants.0[index] = State::Visiting;
                            stack.push(Work::Finish(index));
                            let terms = definitions[index].value.terms();
                            for term in terms.iter().rev() {
                                if let Term::Name(name) = &term.inner
                                    && let Some(dependency) = symbols.constant(name)
                                {
                                    stack.push(Work::Visit(dependency, term.span));
                                }
                            }
                        }
                        State::Visiting => errors.push(cycle(span, &definitions[index].name)),
                        State::Done(_) => {}
                    },
                    Work::Finish(index) => {
                        let definition = &definitions[index];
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
        }
        constants
    }

    pub fn get(&self, index: usize) -> Option<Number> {
        match self.0[index] {
            State::Done(value) => value,
            State::Visiting => None,
            State::Pending => unreachable!("dependencies are visited before evaluation"),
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
                    let Some(index) = symbols.constant(id) else {
                        errors.push(Diagnostic::new(DiagnosticCode::InvalidValue,term.span,format!("Unknown numeric constant '{id}'"))
                            .with_label("expected a numeric constant")
                            .with_help("Check the spelling or declare a file-level constant with const name = value."));
                        return None;
                    };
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
