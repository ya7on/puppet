mod error;

use std::fmt;

use chumsky::prelude::*;
use error::{LexError, LexErrorKind};

use crate::{
    Diagnostic,
    span::{SourceId, Span},
};

const PUNCTUATION: &str = "{}[]:,";

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Token<'src> {
    Ident(&'src str),
    Number(&'src str),
    String(&'src str),
    Color(&'src str),
    Punct(char),
}

impl fmt::Display for Token<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ident(text) | Self::Number(text) | Self::String(text) | Self::Color(text) => {
                f.write_str(text)
            }
            Self::Punct(c) => c.fmt(f),
        }
    }
}

pub(crate) fn lex(id: SourceId, source: &str) -> Result<Vec<(Token<'_>, Span)>, Vec<Diagnostic>> {
    // Keep an exponent sign inside the rejected suffix, e.g. one error for 1e+3.
    let suffix = one_of("eE")
        .then(one_of("+-"))
        .or_not()
        .then(
            any()
                .filter(|c: &char| c.is_ascii_alphanumeric() || matches!(c, '_' | '.'))
                .repeated(),
        )
        .to_slice();
    let number = just::<_, _, extra::Err<LexError<'_>>>('-')
        .or_not()
        .then(text::digits(10))
        .then(just('.').then(text::digits(10)).or_not())
        .to_slice()
        .then(suffix)
        .validate(|(literal, suffix): (&str, &str), extra, emitter| {
            if let Some(first) = suffix.chars().next() {
                let kind = match first {
                    '.' => LexErrorKind::DecimalPoint(extra.slice()),
                    _ => LexErrorKind::NumberSuffix(extra.slice()),
                };
                emitter.emit(LexError::custom(extra.span(), kind));
            }
            Token::Number(literal)
        });
    // Consume the whole candidate, including extra digits and glued identifiers.
    let color = just('#')
        .then(
            any()
                .filter(|c: &char| !c.is_whitespace() && *c != '/' && !PUNCTUATION.contains(*c))
                .repeated(),
        )
        .to_slice()
        .validate(|literal: &str, extra, emitter| {
            if literal.len() != 7 || !literal[1..].bytes().all(|c| c.is_ascii_hexdigit()) {
                emitter.emit(LexError::custom(extra.span(), LexErrorKind::Color(literal)));
            }
            Token::Color(literal)
        });
    let contents = choice((
        none_of(['"', '\\'])
            .filter(|c: &char| !text::Char::is_newline(c))
            .ignored(),
        just('\\').then(one_of(['"', '\\'])).ignored(),
    ))
    .repeated()
    .then_ignore(just('"'))
    .map_err(|err: LexError<'_>| LexError::custom(*err.span(), LexErrorKind::String));
    let string = just('"')
        .ignore_then(contents)
        .to_slice()
        .map(Token::String);
    let token = choice((
        string,
        text::ascii::ident().map(Token::Ident),
        number,
        color,
        one_of(PUNCTUATION).map(Token::Punct),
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
        .map_err(|errors| errors.into_iter().map(error::diagnostic).collect())
}
