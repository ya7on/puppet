//! Parse precedence here and leave type conversion and name lookup to core.
use chumsky::{input::ValueInput, prelude::*};

use crate::{
    ast::{Expression, Operator, Term, Value},
    lexer::Token,
    span::{Span, Spanned},
};

pub(super) fn expression<'tokens, 'src: 'tokens, I>()
-> impl Parser<'tokens, I, Expression, extra::Err<Rich<'tokens, Token<'src>, Span>>> + Clone
where
    I: ValueInput<'tokens, Token = Token<'src>, Span = Span>,
{
    recursive(|expr| {
        let atom = select! {
            Token::Number(text) => Term::Number(text.to_owned()),
            Token::Ident(name) => Term::Name(name.to_owned()),
        }
        .labelled("number or constant name")
        .spanned()
        .map(|term| Expression(vec![term]))
        .or(expr.delimited_by(just(Token::Punct('(')), just(Token::Punct(')'))));

        let unary = just(Token::Punct('-'))
            .to(Term::Negate)
            .spanned()
            .repeated()
            .foldr(atom.spanned(), negate)
            .map(|operand| operand.inner);
        let product_op = select! {
            Token::Punct('*') => Term::Binary(Operator::Multiply),
            Token::Punct('/') => Term::Binary(Operator::Divide),
        }
        .spanned();
        let sum_op = select! {
            Token::Punct('+') => Term::Binary(Operator::Add),
            Token::Punct('-') => Term::Binary(Operator::Subtract),
        }
        .spanned();
        let product = unary
            .clone()
            .foldl(product_op.then(unary).repeated(), binary);
        product
            .clone()
            .foldl(sum_op.then(product).repeated(), binary)
    })
}

fn binary(mut left: Expression, (op, right): (Spanned<Term>, Expression)) -> Expression {
    left.0.extend(right.0);
    left.0.push(op);
    left
}

fn negate(sign: Spanned<Term>, mut operand: Spanned<Expression>) -> Spanned<Expression> {
    // Keep a signed literal intact so -9223372036854775808 fits in Int.
    let terms = &mut operand.inner.0;
    if let [term] = terms.as_mut_slice()
        && term.span == operand.span
        && let Term::Number(number) = &mut term.inner
        && !number.starts_with('-')
    {
        number.insert(0, '-');
        term.span.start = sign.span.start;
    } else {
        terms.push(sign);
    }
    operand
}

impl Expression {
    // A bare name can also be a reference or a boolean. Preserve literal
    // spelling for direct conversion to the type of the destination slot.
    pub(super) fn into_value(mut self, span: Span) -> Value {
        if self.0.len() == 1 && self.0[0].span == span {
            return match self.0.pop().unwrap().inner {
                Term::Name(name) => Value::Identifier(name),
                Term::Number(text) if text.contains('.') => Value::Float(text),
                Term::Number(text) => Value::Integer(text),
                _ => unreachable!("a single term is an operand"),
            };
        }
        Value::Expression(self)
    }
}
