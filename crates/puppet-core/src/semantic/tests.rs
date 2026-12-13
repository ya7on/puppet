mod numeric;

use super::*;
use crate::{
    constraints::Constraint,
    parameter::Parameter,
    registry::Class,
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
    is_abstract: false,
    name: "Base",
    parent: None,
    parameters: &[Parameter {
        name: "extent",
        kind: Type::Float,
        constraints: &[Constraint::Gt(Value::Float(0.))],
        requirement: Requirement::Required,
    }],
};

const MIDDLE: Class = Class {
    is_abstract: false,
    name: "Middle",
    parent: Some("Base"),
    parameters: &[Parameter {
        name: "offset",
        kind: Type::Float,
        constraints: &[],
        requirement: Requirement::Default(Value::Float(1.)),
    }],
};

const CONTAINER: Class = Class {
    is_abstract: false,
    name: "Container",
    parent: Some("Middle"),
    parameters: &[],
};

const ITEM: Class = Class {
    is_abstract: false,
    name: "Item",
    parent: None,
    parameters: &[],
};

const LEAF: Class = Class {
    name: "Leaf",
    parent: Some("Item"),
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
fn children_keep_identity_order_and_parent_properties() {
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
fn validates_children_independently_of_parent_class() {
    let diagnostics = errors("Container { extent:2 Leaf { bad:1 } Item { other:0 } Container {} }");
    assert_eq!(
        diagnostics
            .iter()
            .map(|e| e.message.as_str())
            .collect::<Vec<_>>(),
        [
            "Unknown property 'bad' for 'Leaf'",
            "Unknown property 'other' for 'Item'",
            "Missing required property 'extent' for 'Container'",
        ]
    );
}

#[test]
fn nested_property_slots_are_isolated_from_parents_and_siblings() {
    let branch = Class {
        is_abstract: false,
        name: "Branch",
        parent: Some(ITEM.name),
        parameters: MIDDLE.parameters,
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
            "missing extent",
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
fn name_help_uses_the_registered_classes() {
    let diagnostics = errors("Leaf a {} Leaf a {} typo {}");
    assert_eq!(diagnostics.len(), 2);
    assert_eq!(
        diagnostics[0].help.as_deref(),
        Some("Rename this block or omit its name.")
    );
    assert_eq!(
        diagnostics[1].label,
        "unknown block, expected one of: Base, Middle, Container, Item, Leaf"
    );
    assert_eq!(
        diagnostics[1].help.as_deref(),
        Some("Use a supported block type.")
    );
}

#[test]
fn help_includes_other_classes_when_box_is_registered() {
    let registry = ClassRegistry::new(&[
        Class {
            parent: None,
            ..crate::classes::BOX
        },
        Class {
            parent: None,
            ..crate::classes::MATERIAL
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
    assert_eq!(
        unknown.label,
        "unknown block, expected one of: Box, Material, Item, Leaf"
    );
    assert_eq!(unknown.help.as_deref(), Some("Use a supported block type."));
}

#[test]
fn empty_registry_offers_no_block_suggestions() {
    let registry = ClassRegistry::new(&[]).unwrap();
    let doc = parse("Item {}").unwrap();
    let diagnostics = validate(&doc, &registry).err().expect("unknown block");
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].label, "unknown block");
    assert_eq!(diagnostics[0].help.as_deref(), None);
}

#[test]
fn typed_references_accept_descendants_and_keep_their_instance_ids() {
    let owner = Class {
        is_abstract: false,
        name: "Owner",
        parent: None,
        parameters: &[Parameter {
            name: "target",
            kind: Type::Ref("Item"),
            constraints: &[],
            requirement: Requirement::Required,
        }],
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
        is_abstract: false,
        name: "Owner",
        parent: None,
        parameters: &[Parameter {
            name: "targets",
            kind: Type::Array(&Type::Ref("Item")),
            constraints: &[],
            requirement: Requirement::Required,
        }],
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

#[test]
fn any_preserves_nested_arrays_and_concrete_values_including_references() {
    let registry = ClassRegistry::new(&[
        crate::classes::OBJECT,
        Class {
            is_abstract: false,
            name: "Data",
            parent: Some("Object"),
            parameters: &[Parameter {
                name: "values",
                kind: Type::Any,
                constraints: &[],
                requirement: Requirement::Required,
            }],
        },
    ])
    .unwrap();
    let doc = parse(r##"Data d { values:[1 2.5 #010203 "ball" [item]] } Object item {}"##).unwrap();
    let tree = validate(&doc, &registry).unwrap();
    let items = tree.elements(tree.explicit(tree.roots[0], 0).inner);
    assert_eq!(items[0].inner, Value::Int(1), "integer");
    assert_eq!(items[1].inner, Value::Float(2.5), "decimal");
    assert_eq!(
        items[2].inner,
        Value::Color(crate::Color([1, 2, 3])),
        "color"
    );
    assert_eq!(tree.string(items[3].inner), "ball", "string");
    assert_eq!(
        tree.elements(items[4].inner)[0].inner,
        Value::Ref(tree.roots[1]),
        "forward reference"
    );
}

fn abstract_registry() -> ClassRegistry {
    let owner = Class {
        name: "Owner",
        parameters: &[Parameter {
            name: "target",
            kind: Type::Ref("Base"),
            constraints: &[],
            requirement: Requirement::Required,
        }],
        ..ITEM
    };
    ClassRegistry::new(&[
        owner,
        CONTAINER,
        Class {
            is_abstract: true,
            ..MIDDLE
        },
        Class {
            is_abstract: true,
            ..BASE
        },
    ])
    .unwrap()
}

#[test]
fn abstract_references_accept_indirect_concrete_descendants() {
    let registry = abstract_registry();
    let doc = parse("Owner { target:later } Container later { extent:2 }").unwrap();
    let tree = validate(&doc, &registry).unwrap();
    assert_eq!(
        tree.explicit(tree.roots[0], 0).inner,
        Value::Ref(tree.roots[1]),
        "the reference resolves to the concrete instance"
    );
}

#[test]
fn abstract_instances_are_rejected_without_cascading_reference_or_property_errors() {
    let registry = abstract_registry();
    let source = "Owner { target:bad } Base bad { Middle {} Typo {} }";
    let doc = parse(source).unwrap();
    let errors = validate(&doc, &registry).err().unwrap();
    let [base, middle, typo] = errors.as_slice() else {
        panic!("{errors:?}")
    };
    for (error, class) in [(base, "Base"), (middle, "Middle")] {
        assert_eq!(error.code, InvalidStructure, "{class} cannot start a block");
        assert_eq!(
            &source[error.span.start..error.span.end],
            class,
            "class keyword"
        );
        assert_eq!(
            error.message,
            format!("Cannot instantiate abstract class '{class}'")
        );
        assert!(
            error.help.as_deref().unwrap().contains("concrete subclass"),
            "{class} guidance"
        );
    }
    assert_eq!(
        typo.label, "unknown block, expected one of: Owner, Container",
        "suggest only valid block types inside an invalid parent"
    );
}

#[test]
fn an_abstract_declaration_still_participates_in_duplicate_name_checks() {
    let registry = abstract_registry();
    let doc = parse("Base name {} Container name { extent:1 }").unwrap();
    let errors = validate(&doc, &registry).err().unwrap();
    assert_eq!(
        errors.iter().map(|e| e.code).collect::<Vec<_>>(),
        [DuplicateDeclaration, InvalidStructure],
        "duplicates precede block errors"
    );
}
