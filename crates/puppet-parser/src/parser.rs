use chumsky::{input::ValueInput, prelude::*};

use crate::{
    Diagnostic, DiagnosticCode,
    ast::{Block, Document, Item, Property, Value},
    lexer::Token,
    span::{Span, Spanned},
};

fn number(literal: &str) -> Value {
    let value = literal
        .parse::<f64>()
        .expect("lexer checked decimal syntax");
    if value == 0.0 && literal.bytes().any(|b| matches!(b, b'1'..=b'9')) {
        Value::NumberUnderflow
    } else {
        Value::Number(value)
    }
}

fn grammar<'tokens, 'src: 'tokens, I>()
-> impl Parser<'tokens, I, Vec<Spanned<Block>>, extra::Err<Rich<'tokens, Token<'src>, Span>>>
where
    I: ValueInput<'tokens, Token = Token<'src>, Span = Span>,
{
    let ident = select! { Token::Ident(name) => name.to_owned() }
        .labelled("identifier")
        .spanned();

    let value = recursive(|value| {
        let array = value
            .separated_by(just(Token::Punct(',')))
            .allow_trailing()
            .collect()
            .delimited_by(just(Token::Punct('[')), just(Token::Punct(']')))
            .map(Value::Array);
        choice((
            select! { Token::Number(literal) => number(literal) },
            select! { Token::Ident(name) => Value::Identifier(name.to_owned()) },
            array,
        ))
        .labelled("value")
        .spanned()
    });
    let property = ident
        .then_ignore(just(Token::Punct(':')))
        .then(value)
        .map(|(name, value)| Item::Property(Property { name, value }));

    let block = recursive(|block| {
        let item = property.or(block.map(Item::Block)).spanned();
        ident
            .then(ident.or_not())
            .then(
                item.repeated()
                    .collect()
                    .delimited_by(just(Token::Punct('{')), just(Token::Punct('}'))),
            )
            .map(|((kind, name), body)| Block { kind, name, body })
    });
    block.spanned().repeated().collect()
}

pub(crate) fn parse_tokens(
    tokens: &[(Token<'_>, Span)],
    eof: Span,
) -> Result<Document, Vec<Diagnostic>> {
    // Bound recursion before descending into arbitrarily nested input.
    let mut depth = 0_usize;
    for (token, span) in tokens {
        match token {
            Token::Punct('{' | '[') => depth += 1,
            Token::Punct('}' | ']') => depth = depth.saturating_sub(1),
            _ => continue,
        }
        if depth > 32 {
            return Err(vec![
                Diagnostic::new(
                    DiagnosticCode::InvalidSyntax,
                    *span,
                    "Nesting exceeds 32 levels",
                )
                .with_label("nesting limit reached")
                .with_help("Reduce the combined depth of blocks and arrays to 32 or fewer."),
            ]);
        }
    }
    grammar()
        .parse(tokens.map(eof, |(token, span)| (token, span)))
        .into_result()
        .map(|blocks| Document {
            source: eof.context,
            blocks,
        })
        .map_err(|errors| {
            errors
                .into_iter()
                .map(|error| {
                    let label = if error.found().is_some() {
                        "unexpected token"
                    } else {
                        "unexpected end of file"
                    };
                    Diagnostic::new(
                        DiagnosticCode::InvalidSyntax,
                        *error.span(),
                        error.to_string(),
                    )
                    .with_label(label)
                    .with_help("Check the surrounding braces, brackets, colons and commas.")
                })
                .collect()
        })
}
