use chumsky::{error::RichPattern, input::ValueInput, prelude::*};

use crate::{
    Diagnostic, DiagnosticCode,
    ast::{Block, Document, Item, Property, Value},
    lexer::Token,
    span::{Span, Spanned},
};

fn grammar<'tokens, 'src: 'tokens, I>()
-> impl Parser<'tokens, I, Vec<Spanned<Block>>, extra::Err<Rich<'tokens, Token<'src>, Span>>>
where
    I: ValueInput<'tokens, Token = Token<'src>, Span = Span>,
{
    let ident = select! { Token::Ident(name) => name.to_owned() }
        .labelled("identifier")
        .spanned();

    let scalar = select! {
        Token::Number(literal) => if literal.contains('.') {
            Value::Float(literal.to_owned())
        } else {
            Value::Integer(literal.to_owned())
        },
        Token::Color(text) => Value::Color([1, 3, 5].map(|i| {
            u8::from_str_radix(&text[i..i + 2], 16).expect("lexer validated the color")
        })),
        Token::String(text) => Value::String(text[1..text.len()-1].replace("\\\"", "\"").replace("\\\\", "\\")),
        Token::Ident(name) => Value::Identifier(name.to_owned()),
    }
    .labelled("value");
    let value = recursive(|value| {
        let array = value
            .separated_by(just(Token::Punct(',')))
            .collect()
            .delimited_by(just(Token::Punct('[')), just(Token::Punct(']')))
            .map(Value::Array);
        scalar.or(array).spanned()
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

// Check separators before parsing and bound recursion on untrusted input.
fn check_tokens(tokens: &[(Token<'_>, Span)]) -> Result<(), Vec<Diagnostic>> {
    let mut depth = 0_usize;
    let mut scalar_end = None;
    for (token, span) in tokens {
        if let Token::Punct(delimiter) = token {
            scalar_end = None;
            match delimiter {
                '{' | '[' => depth += 1,
                '}' | ']' => depth = depth.saturating_sub(1),
                _ => continue,
            }
        } else {
            if scalar_end == Some(span.start) {
                return Err(vec![
                    Diagnostic::new(
                        DiagnosticCode::InvalidSyntax,
                        *span,
                        "Missing separator between values",
                    )
                    .with_label("expected a separator before this value")
                    .with_help(
                        "Separate array elements with commas and properties with whitespace.",
                    ),
                ]);
            }
            scalar_end = Some(span.end);
        }
        if depth > 32 {
            return Err(vec![
                Diagnostic::new(
                    DiagnosticCode::InvalidSyntax,
                    *span,
                    "Nesting exceeds 32 levels",
                )
                .with_label("nesting limit reached")
                .with_help("Limit combined block and array nesting to 32 levels."),
            ]);
        }
    }
    Ok(())
}

pub(crate) fn parse_tokens(
    tokens: &[(Token<'_>, Span)],
    eof: Span,
) -> Result<Document, Vec<Diagnostic>> {
    check_tokens(tokens)?;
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
                    let help = if matches!(error.found(), Some(Token::Punct(','))) {
                        "Use commas only between array elements. Separate properties with whitespace."
                    } else if matches!(error.found(), Some(Token::Punct(']'))) {
                        "Check for a trailing comma or an extra closing bracket."
                    } else if error.expected().any(|expected| {
                        matches!(expected, RichPattern::Token(token) if **token == Token::Punct(','))
                    }) {
                        "Separate array elements with commas, including nested arrays."
                    } else {
                        "Check the surrounding braces, brackets and colons."
                    };
                    Diagnostic::new(
                        DiagnosticCode::InvalidSyntax,
                        *error.span(),
                        error.to_string(),
                    )
                    .with_label(label)
                    .with_help(help)
                })
                .collect()
        })
}
