use chumsky::{error::RichPattern, input::ValueInput, prelude::*};

use crate::{
    Diagnostic, DiagnosticCode,
    ast::{Block, Constant, Document, Item, Property, Value},
    expression::expression,
    lexer::Token,
    span::{Span, Spanned},
};

enum Declaration {
    Block(Spanned<Block>),
    Constant(Spanned<Constant>),
}

fn grammar<'tokens, 'src: 'tokens, I>()
-> impl Parser<'tokens, I, Vec<Declaration>, extra::Err<Rich<'tokens, Token<'src>, Span>>>
where
    I: ValueInput<'tokens, Token = Token<'src>, Span = Span>,
{
    let ident = select! { Token::Ident(name) => name.to_owned() }
        .labelled("identifier")
        .spanned();

    let expr = expression();
    let constant = just(Token::Ident("const"))
        .ignore_then(ident.filter(|name: &Spanned<String>| {
            !matches!(name.inner.as_str(), "true" | "false" | "const")
        }))
        .then_ignore(just(Token::Punct('=')))
        .then(expr.clone().spanned())
        .map(|(name, value)| Constant { name, value })
        .spanned();

    let scalar = select! {
        Token::Color(text) => Value::Color([1, 3, 5].map(|i| {
            u8::from_str_radix(&text[i..i + 2], 16).expect("lexer validated the color")
        })),
        Token::String(text) => Value::String(text[1..text.len()-1].replace("\\\"", "\"").replace("\\\\", "\\")),

    }
    .or(expr.map_with(|expr, extra| expr.into_value(extra.span())))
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
            .filter(|kind: &Spanned<String>| kind.inner != "const")
            .then(ident.or_not())
            .then(
                item.repeated()
                    .collect()
                    .delimited_by(just(Token::Punct('{')), just(Token::Punct('}'))),
            )
            .map(|((kind, name), body)| Block { kind, name, body })
    });
    constant
        .map(Declaration::Constant)
        .or(block.spanned().map(Declaration::Block))
        .repeated()
        .collect()
}

// Check separators before parsing and bound recursion on untrusted input.
fn check_tokens(tokens: &[(Token<'_>, Span)]) -> Result<(), Vec<Diagnostic>> {
    let mut depth = 0_usize;
    let mut scalar_end = None;
    for (token, span) in tokens {
        if let Token::Punct(delimiter) = token {
            scalar_end = None;
            match delimiter {
                '{' | '[' | '(' => depth += 1,
                '}' | ']' | ')' => depth = depth.saturating_sub(1),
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
                .with_help("Limit combined block, array and parenthesis nesting to 32 levels."),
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
        .map(|declarations| {
            let mut doc = Document {
                source: eof.context,
                constants: Vec::new(),
                blocks: Vec::new(),
            };
            for declaration in declarations {
                match declaration {
                    Declaration::Block(block) => doc.blocks.push(block),
                    Declaration::Constant(constant) => doc.constants.push(constant),
                }
            }
            doc
        })
        .map_err(|errors| errors.into_iter().map(syntax_diagnostic).collect())
}

fn syntax_diagnostic(error: Rich<'_, Token<'_>, Span>) -> Diagnostic {
    let label = if error.found().is_some() {
        "unexpected token"
    } else {
        "unexpected end of file"
    };
    let expects_comma = error.expected().any(
        |expected| matches!(expected, RichPattern::Token(token) if **token == Token::Punct(',')),
    );
    let help = match error.found() {
        Some(Token::Punct(',')) => {
            "Use commas only between array elements. Separate properties with whitespace."
        }
        Some(Token::Punct(']')) => "Check for a trailing comma or an extra closing bracket.",
        None | Some(Token::Punct('}')) if expects_comma => {
            "Close the array with ']' after the last element."
        }
        _ if expects_comma => "Separate array elements with commas, including nested arrays.",
        _ => "Check the surrounding braces, brackets and colons.",
    };
    Diagnostic::new(
        DiagnosticCode::InvalidSyntax,
        *error.span(),
        error.to_string(),
    )
    .with_label(label)
    .with_help(help)
}
