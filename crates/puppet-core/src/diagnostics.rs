//! Source diagnostics and help for the currently supported Puppet vocabulary.
use puppet_parser::{
    Diagnostic, DiagnosticCode,
    span::{SourceId, Span, Spanned},
};

use crate::{
    classes::{BOX, CYLINDER, box_help},
    registry::ClassRegistry,
};

fn box_only(registry: &ClassRegistry) -> bool {
    registry
        .concrete_classes()
        .map(|class| class.name)
        .eq([BOX.name])
}

pub(crate) fn empty_document(source: SourceId, registry: &ClassRegistry) -> Diagnostic {
    let span = Span {
        context: source,
        start: 0,
        end: 0,
    };
    let (message, help) = if box_only(registry) {
        ("Expected at least one box", box_help::EMPTY)
    } else {
        (
            "Expected at least one block",
            "Add a top-level block of a supported type.",
        )
    };
    Diagnostic::new(DiagnosticCode::MissingDeclaration, span, message)
        .with_label("no blocks found")
        .with_help(help)
}

pub(crate) enum Declaration<'a> {
    Name(&'a ClassRegistry),
    Property(&'static str),
}

impl Declaration<'_> {
    pub fn duplicate(&self, name: &Spanned<String>, first: Span) -> Diagnostic {
        let (kind, help) = match self {
            Self::Name(registry) if box_only(registry) => ("name", box_help::RENAME),
            Self::Name(_) => ("name", "Rename this block or omit its name."),
            Self::Property(class) if *class == BOX.name => ("property", box_help::DUPLICATE),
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

pub(crate) fn unknown_block(kind: &Spanned<String>, registry: &ClassRegistry) -> Diagnostic {
    let diagnostic = Diagnostic::new(
        DiagnosticCode::InvalidStructure,
        kind.span,
        format!("Unknown block type '{}'", kind.inner),
    )
    .with_label("unknown block");
    let names = registry
        .concrete_classes()
        .map(|class| class.name)
        .collect::<Vec<_>>();
    match names.as_slice() {
        [] => return diagnostic,
        [_] => diagnostic,
        _ => diagnostic.with_label(format!(
            "unknown block, expected one of: {}",
            names.join(", ")
        )),
    }
    .with_help("Use a supported block type.")
}

pub(crate) fn forbidden_child(parent: &str, kind: &Spanned<String>) -> Diagnostic {
    Diagnostic::new(
        DiagnosticCode::InvalidStructure,
        kind.span,
        format!("'{parent}' cannot contain a '{}' block", kind.inner),
    )
    .with_label("nested block")
    .with_help(if parent == BOX.name {
        box_help::NESTED
    } else if parent == CYLINDER.name {
        "Move the inner block outside the cylinder."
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
        box_help::PROPERTY
    } else if class == CYLINDER.name {
        "Use 'radius_top', 'radius_bottom', 'height', 'segments', 'x', 'y' or 'z' for a cylinder."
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
    .with_help(if class == BOX.name {
        box_help::MISSING_DIMENSION
    } else {
        "Add the required property to this block."
    })
}
