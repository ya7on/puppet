//! Parser for Puppet source files.

use std::io::{self, Write};

use ariadne::{Config, IndexType, Label, Report, ReportKind, Source};
use chumsky::prelude::*;

#[derive(Debug, PartialEq)]
pub struct Document;

pub type ParseError<'src> = Rich<'src, char>;

/// Until the first declaration is defined, a document contains only whitespace.
pub fn parse(source: &str) -> Result<Document, Vec<ParseError<'_>>> {
    end::<_, extra::Err<ParseError<'_>>>()
        .padded()
        .map(|()| Document)
        .parse(source)
        .into_result()
}

/// Render a diagnostic against the original, unmodified source text.
pub fn write_error(
    writer: impl Write,
    filename: &str,
    source: &str,
    error: &ParseError<'_>,
) -> io::Result<()> {
    let span = (filename, error.span().into_range());
    Report::build(ReportKind::Error, span.clone())
        .with_config(Config::new().with_index_type(IndexType::Byte))
        .with_message("Invalid Puppet syntax")
        .with_label(Label::new(span).with_message(error.reason().to_string()))
        .finish()
        .write((filename, Source::from(source)), writer)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_empty_documents() {
        for source in ["", " \n\t"] {
            assert_eq!(parse(source).unwrap(), Document);
        }
    }

    #[test]
    fn reports_utf8_source_positions() {
        let source = "\n\u{2003}\u{044f}";
        let errors = parse(source).unwrap_err();
        assert_eq!(errors[0].span().into_range(), 4..6);

        let mut output = Vec::new();
        write_error(&mut output, "test.puppet", source, &errors[0]).unwrap();
        let report = String::from_utf8(output).unwrap();
        assert!(report.contains("test.puppet:2:2"), "{report}");
    }
}
