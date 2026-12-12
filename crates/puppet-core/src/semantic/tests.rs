mod numeric;

use super::*;
use crate::{
    constraints::Constraint,
    parameter::Parameter,
    registry::{Class, ClassKind},
    types::{Type, Value},
};
use puppet_parser::{
    DiagnosticCode::{DuplicateDeclaration, InvalidStructure, InvalidValue, MissingDeclaration},
    parse, parse_source,
    span::SourceId,
};

// Synthetic classes exercise semantic validation without a geometry binding.
fn validate<'doc>(
    document: &'doc Document,
    registry: &'doc ClassRegistry,
) -> Result<ObjectTree<'doc>, Vec<Diagnostic>> {
    super::validate(document, registry, |_, _, _, _| None, |_, _, _| {})
}

const BASE: Class = Class {
    name: "Base",
    parent: None,
    kind: ClassKind::Abstract,
    parameters: &[Parameter {
        name: "extent",
        kind: Type::Float,
        constraints: &[Constraint::Gt(Value::Float(0.))],
        requirement: Requirement::Required,
    }],
    children: &["Item"],
};

const MIDDLE: Class = Class {
    name: "Middle",
    parent: Some("Base"),
    kind: ClassKind::Abstract,
    parameters: &[Parameter {
        name: "offset",
        kind: Type::Float,
        constraints: &[],
        requirement: Requirement::Default(Value::Float(1.)),
    }],
    children: &[],
};

const CONTAINER: Class = Class {
    name: "Container",
    parent: Some("Middle"),
    kind: ClassKind::Concrete,
    parameters: &[],
    children: &[],
};

const ITEM: Class = Class {
    name: "Item",
    parent: None,
    kind: ClassKind::Abstract,
    parameters: &[],
    children: &[],
};

const LEAF: Class = Class {
    name: "Leaf",
    parent: Some("Item"),
    kind: ClassKind::Concrete,
    ..ITEM
};

fn registry() -> ClassRegistry {
    ClassRegistry::new(&[CONTAINER, MIDDLE, BASE, LEAF, ITEM]).unwrap()
}

fn errors(source: &str) -> Vec<Diagnostic> {
    validate(&parse(source).unwrap(), &registry())
        .err()
        .expect("expected invalid source")
}

#[test]
fn inherits_required_parameters_and_validates_explicit_values() {
    let missing = errors("Container {}");
    assert_eq!(missing.len(), 1);
    assert_eq!(missing[0].code, MissingDeclaration);
    assert_eq!(
        missing[0].message,
        "Missing required property 'extent' for 'Container'"
    );

    let invalid = errors("Container { extent: 0 }");
    assert_eq!(invalid.len(), 1);
    assert_eq!(invalid[0].code, InvalidValue);
    assert_eq!(invalid[0].message, "'extent' must be positive");
}

#[test]
fn inherited_defaults_yield_to_explicit_values_with_source_spans() {
    let registry = registry();
    let source = "Container { extent: 1 } Container { offset: -4 extent: 2 }";
    let doc = parse_source(SourceId(42), source).unwrap();
    let tree = validate(&doc, &registry).unwrap();
    let [a, b] = tree.roots[..] else {
        panic!("expected two roots")
    };
    assert_ne!(a, b);
    let class = registry.get("Container").unwrap();
    assert_eq!(tree[a].class_id, class.id);
    assert_eq!(tree[b].class_id, class.id);
    let offset = class.slot("offset").unwrap();
    assert!(matches!(
        tree.properties(a)[offset],
        Some(Argument::Default(Value::Float(1.)))
    ));
    let Some(Argument::Explicit { value, span }) = &tree.properties(b)[offset] else {
        panic!("expected explicit offset");
    };
    assert_eq!(*value, Value::Float(-4.));
    assert_eq!(span.context, SourceId(42));
    assert_eq!(&source[span.into_range()], "-4");
}

#[test]
fn inherited_child_permissions_keep_identity_order_and_parent_properties() {
    let registry = registry();
    let doc = parse("Container { extent: 2 Leaf first {} Leaf second {} offset:1 } Leaf third {}")
        .unwrap();
    let tree = validate(&doc, &registry).unwrap();
    let [root, third] = tree.roots[..] else {
        panic!("expected two roots")
    };
    let [first, second] = tree[root].children[..] else {
        panic!("expected two children")
    };
    assert_ne!(first, second);
    assert_ne!(first, root);
    let leaf = registry.get("Leaf").unwrap();
    for (id, name) in [(first, "first"), (second, "second"), (third, "third")] {
        assert_eq!(tree[id].class_id, leaf.id, "{name}");
        assert_eq!(tree[id].name, Some(name));
        assert!(tree.properties(id).is_empty(), "{name}");
    }
    let parent = registry.get("Container").unwrap();
    assert_ne!(parent.id, leaf.id);
    assert_eq!(tree[root].class_id, parent.id);
    assert_eq!(
        tree.properties(root)[parent.slot("extent").unwrap()]
            .unwrap()
            .value()
            .float(),
        2.
    );
    assert_eq!(
        tree.properties(root)[parent.slot("offset").unwrap()]
            .unwrap()
            .value()
            .float(),
        1.
    );
}

#[test]
fn validates_permitted_children_and_skips_forbidden_bodies() {
    let source =
        "Container { extent: 2 Leaf { bad: 1 } Item { ignored:0 } Container { ignored:0 } }";
    let diagnostics = errors(source);
    let expected = [
        (
            "bad",
            "unknown property",
            "Unknown property 'bad' for 'Leaf'",
        ),
        (
            "Item",
            "nested block",
            "'Container' cannot contain a 'Item' block",
        ),
        (
            "Container",
            "nested block",
            "'Container' cannot contain a 'Container' block",
        ),
    ];
    assert_eq!(diagnostics.len(), expected.len());
    for (error, (token, label, message)) in diagnostics.iter().zip(expected) {
        assert_eq!(error.code, InvalidStructure, "{token}");
        assert_eq!(error.label, label, "{token}");
        assert_eq!(error.message, message, "{token}");
        let start = source.rfind(token).unwrap();
        assert_eq!(
            error.span.into_range(),
            start..start + token.len(),
            "{token}"
        );
    }
}

#[test]
fn nested_property_slots_are_isolated_from_parents_and_siblings() {
    let branch = Class {
        name: "Branch",
        parent: Some(ITEM.name),
        parameters: MIDDLE.parameters,
        ..LEAF
    };
    let registry = ClassRegistry::new(&[CONTAINER, MIDDLE, BASE, ITEM, branch]).unwrap();
    let doc = parse(
        "Container {
            offset:4
            Branch { offset:7 }
            Branch {}
            extent: 2
        }",
    )
    .unwrap();
    let tree = validate(&doc, &registry).unwrap();
    let parent = tree.roots[0];
    let [first, second] = tree[parent].children[..] else {
        panic!("expected two branches")
    };
    let offset = registry.get("Container").unwrap().slot("offset").unwrap();
    assert_eq!(tree.properties(parent)[offset].unwrap().value().float(), 4.);
    assert_eq!(tree.properties(first)[0].unwrap().value().float(), 7.);
    assert_eq!(tree.properties(second)[0].unwrap().value().float(), 1.);

    let invalid = parse("Container { Branch { offset:bad } extent:bad }").unwrap();
    let errors = validate(&invalid, &registry)
        .err()
        .expect("invalid offsets and extents");
    let messages: Vec<_> = errors.iter().map(|error| error.message.as_str()).collect();
    assert_eq!(
        messages,
        [
            "Expected a number for 'offset'",
            "Expected a number for 'extent'",
        ]
    );
}

#[test]
fn unknown_property_help_uses_the_resolved_parameters() {
    let diagnostics = errors("Container { extent:1 bad:2 } Leaf { bad:3 }");
    assert_eq!(diagnostics.len(), 2);
    assert_eq!(
        diagnostics[0].help.as_deref(),
        Some("Available properties for 'Container': extent, offset.")
    );
    assert_eq!(
        diagnostics[1].help.as_deref(),
        Some("Remove this property. 'Leaf' accepts no properties.")
    );
}

#[test]
fn structural_help_for_other_classes_does_not_suggest_box_properties() {
    let diagnostics = errors("Container { bad:1 bad:2 offset:bad offset:1 Container {} }");
    let labels: Vec<_> = diagnostics.iter().map(|d| d.label.as_ref()).collect();
    assert_eq!(
        labels,
        [
            "unknown property",
            "declared again here",
            "expected a number (Float)",
            "declared again here",
            "nested block",
            "missing extent"
        ]
    );
    for diagnostic in diagnostics {
        let help = diagnostic.help.unwrap();
        assert!(
            !help.to_ascii_lowercase().contains("box") && !help.contains("width"),
            "{help}"
        );
    }
}

#[test]
fn document_and_name_help_use_the_registered_concrete_classes() {
    let empty = errors("");
    assert_eq!(empty[0].message, "Expected at least one block");
    assert_eq!(
        empty[0].help.as_deref(),
        Some("Add a top-level block of a supported type.")
    );
    let diagnostics = errors("Leaf a {} Leaf a {} typo {}");
    assert_eq!(diagnostics.len(), 2);
    assert_eq!(
        diagnostics[0].help.as_deref(),
        Some("Rename this block or omit its name.")
    );
    assert_eq!(
        diagnostics[1].label,
        "unknown block, expected one of: Container, Leaf"
    );
    assert_eq!(
        diagnostics[1].help.as_deref(),
        Some("Use a supported block type.")
    );
}

#[test]
fn help_includes_other_concrete_classes_when_box_is_registered() {
    let registry = ClassRegistry::new(&[
        Class {
            parent: None,
            ..crate::classes::BOX
        },
        ITEM,
        LEAF,
    ])
    .unwrap();
    let doc = parse("Box a { width:1 height:2 depth:3 } Leaf a {} typo {}").unwrap();
    let diagnostics = validate(&doc, &registry).err().expect("invalid source");
    let [duplicate, unknown] = diagnostics.as_slice() else {
        panic!("expected a duplicate name and an unknown block, got {diagnostics:?}");
    };
    assert_eq!(duplicate.code, DuplicateDeclaration);
    assert_eq!(
        duplicate.help.as_deref(),
        Some("Rename this block or omit its name.")
    );
    assert_eq!(unknown.code, InvalidStructure);
    assert_eq!(unknown.label, "unknown block, expected one of: Box, Leaf");
    assert_eq!(unknown.help.as_deref(), Some("Use a supported block type."));

    let empty = parse("").unwrap();
    let errors = validate(&empty, &registry).err().expect("empty document");
    assert_eq!(errors[0].message, "Expected at least one block");
    assert_eq!(
        errors[0].help.as_deref(),
        Some("Add a top-level block of a supported type.")
    );
}

#[test]
fn abstract_only_registry_offers_no_block_suggestions() {
    let registry = ClassRegistry::new(&[ITEM]).unwrap();
    let doc = parse("Item {}").unwrap();
    let diagnostics = validate(&doc, &registry).err().expect("abstract block");
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].label, "unknown block");
    assert_eq!(diagnostics[0].help.as_deref(), None);
}

#[test]
fn typed_references_accept_descendants_and_keep_their_instance_ids() {
    let owner = Class {
        name: "Owner",
        parent: None,
        parameters: &[Parameter {
            name: "target",
            kind: Type::Ref("Item"),
            constraints: &[],
            requirement: Requirement::Required,
        }],
        ..LEAF
    };
    let registry = ClassRegistry::new(&[owner, ITEM, LEAF]).unwrap();
    let doc = parse("Owner {target:later} Leaf later {}").unwrap();
    let tree = validate(&doc, &registry).unwrap();
    let reference = tree.properties(tree.roots[0])[0].unwrap().value();
    assert_eq!(reference, Value::Ref(tree.roots[1]));
    // IDs belong to a single document, so they cannot be a registry default.
    assert!(!reference.valid_constant_for(Type::Ref("Item")));
}

#[test]
fn arrays_resolve_forward_references_and_keep_element_order() {
    let owner = Class {
        name: "Owner",
        parent: None,
        parameters: &[Parameter {
            name: "targets",
            kind: Type::Array(&Type::Ref("Item")),
            constraints: &[],
            requirement: Requirement::Required,
        }],
        ..LEAF
    };
    let registry = ClassRegistry::new(&[owner, ITEM, LEAF]).unwrap();
    let doc = parse("Owner {targets:[b a]} Leaf a {} Leaf b {}").unwrap();
    let tree = validate(&doc, &registry).unwrap();
    let array = tree.properties(tree.roots[0])[0].unwrap().value();
    assert_eq!(
        tree.elements(array)
            .iter()
            .map(|item| item.inner)
            .collect::<Vec<_>>(),
        [Value::Ref(tree.roots[2]), Value::Ref(tree.roots[1])],
        "references in input order"
    );
    assert!(
        !array.valid_constant_for(Type::Array(&Type::Ref("Item"))),
        "tree-local indices cannot be defaults"
    );
}
