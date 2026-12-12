use std::fmt;

use chumsky::prelude::*;

use crate::{
    Diagnostic,
    span::{SourceId, Span},
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Token<'src> {
    Ident(&'src str),
    Number(&'src str),
    Punct(char),
}

impl fmt::Display for Token<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ident(text) | Self::Number(text) => f.write_str(text),
            Self::Punct(c) => c.fmt(f),
        }
    }
}

pub(crate) fn lex(id: SourceId, source: &str) -> Result<Vec<(Token<'_>, Span)>, Vec<Diagnostic>> {
    let number = just::<_, _, extra::Err<Rich<'_, char, Span>>>('-')
        .or_not()
        .then(text::digits(10))
        .then(just('.').then(text::digits(10)).or_not())
        .to_slice()
        .map(Token::Number);
    let token = choice((
        text::ascii::ident().map(Token::Ident),
        number,
        one_of("{}[]:,").map(Token::Punct),
    ));

    let comment = just("//")
        .then(
            any()
                .filter(|c: &char| !text::Char::is_newline(c))
                .repeated(),
        )
        .ignored();
    let trivia = choice((
        any().filter(|c: &char| c.is_whitespace()).ignored(),
        comment,
    ))
    .repeated();
    let lexer = token
        .map_with(|token, extra| (token, extra.span()))
        .then_ignore(trivia)
        .repeated()
        .collect()
        .padded_by(trivia);

    lexer
        .parse(source.with_context::<Span>(id))
        .into_result()
        .map_err(|errors: Vec<Rich<'_, char, Span>>| {
            errors
                .into_iter()
                .map(|error| Diagnostic::new("P0100", *error.span(), error.to_string()))
                .collect()
        })
}
