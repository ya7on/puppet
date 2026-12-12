//! Source diagnostics and help for the currently supported Puppet vocabulary.
use puppet_parser::{
    Diagnostic, DiagnosticCode,
    span::{SourceId, Span, Spanned},
};

use crate::classes::{BOX, SIZE};

pub(crate) fn empty_document(source: SourceId) -> Diagnostic {
    let span = Span {
        context: source,
        start: 0,
        end: 0,
    };
    Diagnostic::new(
        DiagnosticCode::MissingDeclaration,
        span,
        "Expected at least one box",
    )
    .with_label("no blocks found")
    .with_help("Add a top-level box such as box { size: [1, 1, 1] }.")
}

pub(crate) enum Declaration {
    Name,
    Property(&'static str),
}

impl Declaration {
    pub fn duplicate(&self, name: &Spanned<String>, first: Span) -> Diagnostic {
        let (kind, help) = match self {
            Self::Name => ("name", "Rename this box or omit its name."),
            Self::Property(class) if *class == BOX.name => (
                "property",
                "Keep only one declaration of this property in the box.",
            ),
            Self::Property(_) => (
                "property",
                "Keep only one declaration of this property in the block.",
            ),
        };
        Diagnostic::new(
            DiagnosticCode::DuplicateDeclaration,
            name.span,
            format!("Duplicate {kind} '{}'", name.inner),
        )
        .with_label("declared again here")
        .with_help(help)
        .with_previous(first)
    }
}

pub(crate) fn unknown_block(kind: &Spanned<String>) -> Diagnostic {
    Diagnostic::new(
        DiagnosticCode::InvalidStructure,
        kind.span,
        format!("Unknown block type '{}'", kind.inner),
    )
    .with_label("unknown block")
    .with_help("Use the lowercase block type 'box'.")
}

pub(crate) fn forbidden_child(parent: &str, kind: &Spanned<String>) -> Diagnostic {
    Diagnostic::new(
        DiagnosticCode::InvalidStructure,
        kind.span,
        format!("'{parent}' cannot contain a '{}' block", kind.inner),
    )
    .with_label("nested block")
    .with_help(if parent == BOX.name {
        "Move the inner block outside the box."
    } else {
        "Move the inner block to a permitted parent."
    })
}

pub(crate) fn unknown_property(class: &str, name: &Spanned<String>) -> Diagnostic {
    Diagnostic::new(
        DiagnosticCode::InvalidStructure,
        name.span,
        format!("Unknown property '{}' for '{class}'", name.inner),
    )
    .with_label("unknown property")
    .with_help(if class == BOX.name {
        "Use 'size' or 'position' for a box."
    } else {
        "Use a property declared by this class or its ancestors."
    })
}

pub(crate) fn missing_property(class: &str, name: &str, span: Span) -> Diagnostic {
    Diagnostic::new(
        DiagnosticCode::MissingDeclaration,
        span,
        format!("Missing required property '{name}' for '{class}'"),
    )
    .with_label(format!("missing {name}"))
    .with_help(if class == BOX.name && name == SIZE.name {
        "Add a size such as size: [1, 1, 1] inside this box."
    } else {
        "Add the required property to this block."
    })
}
