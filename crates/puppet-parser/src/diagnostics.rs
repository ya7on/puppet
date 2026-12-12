use std::borrow::Cow;
use std::fmt;
use std::io::{self, Write};

use ariadne::{Color, Config, IndexType, Label, Report, ReportKind, Source};

use crate::span::{Span, Spanned};

/// Stable public classes shared by source diagnostics and the CLI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagnosticCode {
    InvalidSyntax,
    DuplicateDeclaration,
    InvalidStructure,
    MissingDeclaration,
    InvalidValue,
    FileError,
    ExportError,
    UnusedMaterial,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
}

impl DiagnosticCode {
    pub fn severity(self) -> Severity {
        match self {
            Self::UnusedMaterial => Severity::Warning,
            Self::InvalidSyntax
            | Self::DuplicateDeclaration
            | Self::InvalidStructure
            | Self::MissingDeclaration
            | Self::InvalidValue
            | Self::FileError
            | Self::ExportError => Severity::Error,
        }
    }

    /// The diagnostic catalog in The Puppet Book.
    pub const CATALOG_URL: &'static str = "https://ya7on.github.io/puppet/errors.html";

    /// mdBook lowercases the diagnostic code when generating the heading ID.
    pub fn documentation_url(self) -> String {
        format!(
            "{}#{}",
            Self::CATALOG_URL,
            self.to_string().to_ascii_lowercase()
        )
    }
}

impl fmt::Display for DiagnosticCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidSyntax => "P001",
            Self::DuplicateDeclaration => "P002",
            Self::InvalidStructure => "P003",
            Self::MissingDeclaration => "P004",
            Self::InvalidValue => "P005",
            Self::FileError => "P006",
            Self::ExportError => "P007",
            Self::UnusedMaterial => "W001",
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub code: DiagnosticCode,
    pub message: String,
    pub span: Span,
    pub label: Cow<'static, str>,
    pub help: Option<Cow<'static, str>>,
    pub note: Option<&'static str>,
    pub previous: Option<Span>,
    pub related: Option<Spanned<Cow<'static, str>>>,
}

impl Diagnostic {
    pub fn new(code: DiagnosticCode, span: Span, message: impl Into<String>) -> Self {
        Self {
            code,
            span,
            message: message.into(),
            label: "here".into(),
            help: None,
            note: None,
            previous: None,
            related: None,
        }
    }

    pub fn with_label(mut self, label: impl Into<Cow<'static, str>>) -> Self {
        self.label = label.into();
        self
    }

    pub fn with_help(mut self, help: impl Into<Cow<'static, str>>) -> Self {
        self.help = Some(help.into());
        self
    }

    pub fn with_note(mut self, note: &'static str) -> Self {
        self.note = Some(note);
        self
    }

    pub fn with_previous(mut self, previous: Span) -> Self {
        self.previous = Some(previous);
        self
    }

    pub fn with_related(mut self, span: Span, label: impl Into<Cow<'static, str>>) -> Self {
        self.related = Some(Spanned {
            span,
            inner: label.into(),
        });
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
    write_diagnostics(writer, filename, source, std::slice::from_ref(error))
}

/// Render diagnostics in order, indexing the original, unmodified source once.
pub fn write_diagnostics(
    mut writer: impl Write,
    filename: &str,
    source: &str,
    diagnostics: &[Diagnostic],
) -> io::Result<()> {
    if diagnostics.is_empty() {
        return Ok(());
    }

    let source = Source::from(source);
    for diagnostic in diagnostics {
        let span = (filename, diagnostic.span.into_range());
        let (level, color) = match diagnostic.code.severity() {
            Severity::Error => ("error", Color::Red),
            Severity::Warning => ("warning", Color::Yellow),
        };
        let header = format!("{level}[{}]", diagnostic.code);
        let mut report = Report::build(ReportKind::Custom(&header, color), span.clone())
            .with_config(Config::new().with_index_type(IndexType::Byte))
            .with_message(&diagnostic.message)
            .with_label(Label::new(span).with_message(&diagnostic.label));
        let url = diagnostic.code.documentation_url();
        report = report.with_help(match diagnostic.help.as_deref() {
            Some(help) => format!("{help}\n{url}"),
            None => url,
        });
        if let Some(note) = diagnostic.note {
            report = report.with_note(note);
        }
        if let Some(first) = diagnostic.previous {
            // Keep both labels in one source excerpt, anchored at the duplicate.
            report = report.with_label(
                Label::new((filename, first.into_range()))
                    .with_order(-1)
                    .with_message("first declared here"),
            );
        }
        if let Some(related) = &diagnostic.related {
            let order = if related.span.start < diagnostic.span.start {
                -1
            } else {
                1
            };
            report = report.with_label(
                Label::new((filename, related.span.into_range()))
                    .with_order(order)
                    .with_message(&related.inner),
            );
        }
        report.finish().write((filename, &source), &mut writer)?;
    }
    Ok(())
}
