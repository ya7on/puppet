use std::fmt;

use chumsky::error::{Rich, RichReason};

use crate::{Diagnostic, DiagnosticCode, span::Span};

pub(super) type LexError<'src> = Rich<'src, char, Span, LexErrorKind<'src>>;

pub(super) enum LexErrorKind<'src> {
    DecimalPoint(&'src str),
    NumberSuffix(&'src str),
    Color(&'src str),
    String,
}

impl fmt::Display for LexErrorKind<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DecimalPoint(literal) => write!(
                f,
                "Malformed numeric literal '{literal}' (use one decimal point with digits on both sides)"
            ),
            Self::NumberSuffix(literal) => write!(
                f,
                "Malformed numeric literal '{literal}' (unexpected suffix)"
            ),
            Self::Color(literal) => write!(f, "Malformed color literal '{literal}'"),
            Self::String => f.write_str("Invalid string literal"),
        }
    }
}

pub(super) fn diagnostic(error: LexError<'_>) -> Diagnostic {
    let span = *error.span();
    let code = DiagnosticCode::InvalidSyntax;
    if let RichReason::Custom(kind) = error.reason() {
        let report = Diagnostic::new(code, span, kind.to_string());
        return match kind {
            LexErrorKind::String => report
                .with_label("expected a closing quote or a valid escape")
                .with_help(r#"Close the string on the same line. Escape quotes with \" and backslashes with \\."#),
            LexErrorKind::Color(_) => report
                .with_label("expected #RRGGBB")
                .with_help("Use exactly six hexadecimal digits after #, for example #FF0000."),
            LexErrorKind::DecimalPoint(_) | LexErrorKind::NumberSuffix(_) => report
                .with_label("expected a number like 1 or -0.5")
                .with_help("Omit units and exponents. Separate the next property with whitespace."),
        };
    }
    if error.expected().len() > 1
        && let Some(found) = error.found()
    {
        return Diagnostic::new(code, span, format!("Unrecognized character {found:?}"))
            .with_label("unexpected character")
            .with_help(match found {
                ',' => "Separate properties and array elements with whitespace.",
                _ => "Remove this character or start a comment with //.",
            });
    }
    Diagnostic::new(code, span, error.to_string())
        .with_label("incomplete token")
        .with_help("Check the preceding number, quoted string or // comment marker.")
}
