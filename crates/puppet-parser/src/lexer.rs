use std::fmt;

use chumsky::{error::RichReason, prelude::*};

use crate::{
    Diagnostic, DiagnosticCode,
    span::{SourceId, Span},
};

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
    const INVALID_STRING: &str = "Invalid string literal";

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
    let number = just::<_, _, extra::Err<Rich<'_, char, Span>>>('-')
        .or_not()
        .then(text::digits(10))
        .then(just('.').then(text::digits(10)).or_not())
        .to_slice()
        .then(suffix)
        .validate(|(literal, suffix): (&str, &str), extra, emitter| {
            if !suffix.is_empty() {
                let reason = if suffix.starts_with('.') {
                    "use one decimal point with digits on both sides"
                } else {
                    "unexpected suffix"
                };
                emitter.emit(Rich::custom(
                    extra.span(),
                    format!("Malformed numeric literal '{literal}{suffix}' ({reason})"),
                ));
            }
            Token::Number(literal)
        });
    // Consume the whole candidate, including extra digits and glued identifiers.
    let color = just('#')
        .then(
            any()
                .filter(|c: &char| !c.is_whitespace() && !"{}[]:/".contains(*c))
                .repeated(),
        )
        .to_slice()
        .validate(|literal: &str, extra, emitter| {
            if literal.len() != 7 || !literal[1..].bytes().all(|c| c.is_ascii_hexdigit()) {
                emitter.emit(Rich::custom(
                    extra.span(),
                    format!("Malformed color literal '{literal}'"),
                ));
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
    .map_err(|err: Rich<'_, char, Span>| Rich::custom(*err.span(), INVALID_STRING));
    let string = just('"')
        .ignore_then(contents)
        .to_slice()
        .map(Token::String);
    let token = choice((
        string,
        text::ascii::ident().map(Token::Ident),
        number,
        color,
        one_of("{}[]:").map(Token::Punct),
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
                .map(|error| {
                    let span = *error.span();
                    if let RichReason::Custom(message) = error.reason() {
                        if message == INVALID_STRING {
                            return Diagnostic::new(DiagnosticCode::InvalidSyntax, span, message)
                                .with_label("expected a closing quote or a valid escape")
                                .with_help(r#"Close the string on the same line. Escape quotes with \" and backslashes with \\."#);
                        }
                        if source[span.into_range()].starts_with('#') {
                            return Diagnostic::new(DiagnosticCode::InvalidSyntax, span, message)
                                .with_label("expected #RRGGBB")
                                .with_help("Use exactly six hexadecimal digits after #, for example #FF0000.");
                        }
                        return Diagnostic::new(DiagnosticCode::InvalidSyntax, span, message)
                            .with_label("expected a number like 1 or -0.5")
                            .with_help("Omit units and exponents. Separate the next property with whitespace.");
                    }
                    if error.expected().len() > 1
                        && let Some(found) = error.found()
                    {
                        return Diagnostic::new(
                            DiagnosticCode::InvalidSyntax,
                            span,
                            format!("Unrecognized character {found:?}"),
                        )
                        .with_label("unexpected character")
                        .with_help(match found {
                            ',' => "Separate properties and array elements with whitespace.",
                            _ => "Remove this character or start a comment with //.",
                        });
                    }
                    Diagnostic::new(DiagnosticCode::InvalidSyntax, span, error.to_string())
                        .with_label("incomplete token")
                        .with_help("Check the preceding number, quoted string or // comment marker.")
                })
                .collect()
        })
}
