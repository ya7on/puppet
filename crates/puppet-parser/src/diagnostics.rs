use std::io::{self, Write};

use ariadne::{Config, IndexType, Label, Report, ReportKind, Source};

use crate::span::Span;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub code: &'static str,
    pub message: String,
    pub span: Span,
    pub previous: Option<Span>,
}

impl Diagnostic {
    pub fn new(code: &'static str, span: Span, message: impl Into<String>) -> Self {
        Self {
            code,
            span,
            message: message.into(),
            previous: None,
        }
    }

    pub fn with_previous(mut self, previous: Span) -> Self {
        self.previous = Some(previous);
        self
    }
}

/// Render against the same unmodified source that produced the diagnostic.
pub fn write_error(
    writer: impl Write,
    filename: &str,
    source: &str,
    error: &Diagnostic,
) -> io::Result<()> {
    write_errors(writer, filename, source, std::slice::from_ref(error))
}

/// Render diagnostics in order, indexing the original, unmodified source once.
pub fn write_errors(
    mut writer: impl Write,
    filename: &str,
    source: &str,
    errors: &[Diagnostic],
) -> io::Result<()> {
    if errors.is_empty() {
        return Ok(());
    }

    let source = Source::from(source);
    for error in errors {
        let span = (filename, error.span.into_range());
        let mut report = Report::build(ReportKind::Error, span.clone())
            .with_config(Config::new().with_index_type(IndexType::Byte))
            .with_code(error.code)
            .with_message(&error.message)
            .with_label(Label::new(span).with_message("here"));
        if let Some(first) = error.previous {
            // Keep both labels in one source excerpt, anchored at the duplicate.
            report = report.with_label(
                Label::new((filename, first.into_range()))
                    .with_order(-1)
                    .with_message("first declared here"),
            );
        }
        report.finish().write((filename, &source), &mut writer)?;
    }
    Ok(())
}
