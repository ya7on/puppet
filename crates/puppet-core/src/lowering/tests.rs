use super::*;
use crate::{
    classes::{BOX, CYLINDER, DEPTH, HEIGHT, RADIUS_BOTTOM, RADIUS_TOP, SEGMENTS, WIDTH, X, Y, Z},
    constraints::Constraint,
    parameter::{Parameter, Requirement},
    registry::Class,
    types::Type,
};

#[test]
fn rejects_unmapped_objects_before_lowering() {
    let registry = ClassRegistry::new(&[Class {
        name: "Container",
        parent: None,
        kind: ClassKind::Concrete,
        parameters: &[],
        children: &[],
    }])
    .unwrap();
    assert_eq!(
        Lowering::bind(registry).err(),
        Some(BindingError::UnsupportedClass("Container"))
    );
}

#[test]
fn rejects_incompatible_box_declarations_at_binding_time() {
    const fn with_width(width: Parameter) -> [Parameter; 6] {
        [X, Y, Z, width, HEIGHT, DEPTH]
    }
    const fn with_x(x: Parameter) -> [Parameter; 6] {
        [x, Y, Z, WIDTH, HEIGHT, DEPTH]
    }
    const INVALID: &[(&str, &[Parameter])] = &[
        ("missing x", &[Y, Z, WIDTH, HEIGHT, DEPTH]),
        ("missing y", &[X, Z, WIDTH, HEIGHT, DEPTH]),
        ("missing z", &[X, Y, WIDTH, HEIGHT, DEPTH]),
        ("missing width", &[X, Y, Z, HEIGHT, DEPTH]),
        ("missing height", &[X, Y, Z, WIDTH, DEPTH]),
        ("missing depth", &[X, Y, Z, WIDTH, HEIGHT]),
        (
            "optional width",
            &with_width(Parameter {
                requirement: Requirement::Optional,
                ..WIDTH
            }),
        ),
        (
            "optional x",
            &with_x(Parameter {
                requirement: Requirement::Optional,
                ..X
            }),
        ),
        (
            "integer x",
            &with_x(Parameter {
                kind: Type::Int,
                requirement: Requirement::Required,
                ..X
            }),
        ),
        (
            "inclusive maximum leaves no usable half-extent",
            &with_width(Parameter {
                constraints: &[
                    Constraint::Gt(Value::Float(0.)),
                    Constraint::Lte(Value::Float(f32::from_bits(1))),
                ],
                ..WIDTH
            }),
        ),
        (
            "exclusive maximum leaves no usable half-extent",
            &with_width(Parameter {
                constraints: &[
                    Constraint::Gt(Value::Float(0.)),
                    Constraint::Lt(Value::Float(f32::from_bits(2))),
                ],
                ..WIDTH
            }),
        ),
        (
            "zero allowed",
            &with_width(Parameter {
                constraints: &[Constraint::Gte(Value::Float(0.))],
                ..WIDTH
            }),
        ),
        (
            "integer width",
            &with_width(Parameter {
                kind: Type::Int,
                constraints: &[Constraint::Gt(Value::Int(0))],
                ..WIDTH
            }),
        ),
        (
            "defaulted width",
            &with_width(Parameter {
                requirement: Requirement::Default(Value::Float(1.)),
                ..WIDTH
            }),
        ),
    ];
    for &(reason, parameters) in INVALID {
        let registry = ClassRegistry::new(&[Class {
            parent: None,
            parameters,
            ..BOX
        }])
        .unwrap();
        assert_eq!(
            Lowering::bind(registry).err(),
            Some(BindingError::IncompatiblePrimitive("Box")),
            "{reason}"
        );
    }
    let registry = ClassRegistry::new(&[Class {
        parent: None,
        parameters: &[X, Y, Z, WIDTH, HEIGHT, DEPTH],
        children: &["Box"],
        ..BOX
    }])
    .unwrap();
    assert_eq!(
        Lowering::bind(registry).err(),
        Some(BindingError::IncompatiblePrimitive("Box")),
        "unsupported children"
    );
}

#[test]
fn distinct_class_ids_can_share_box_lowering_with_reordered_properties() {
    let registry = ClassRegistry::new(&[
        Class {
            name: "Object",
            parent: None,
            kind: ClassKind::Abstract,
            parameters: &[],
            children: &[],
        },
        Class {
            name: "Derived",
            parent: Some(BOX.name),
            parameters: &[],
            ..BOX
        },
        Class {
            parent: Some("Object"),
            parameters: &[Z, DEPTH, Y, HEIGHT, WIDTH, X],
            ..BOX
        },
    ])
    .unwrap();
    let lowering = Lowering::bind_with(registry, |class| match class.name {
        "Derived" => Plan::bind_box(class),
        _ => Plan::bind(class),
    })
    .unwrap();
    let registry = &lowering.registry;
    let doc = puppet_parser::parse(
        "Derived a {z:1 x:-2 width:1 height:2 depth:3}
         Box {width:3 height:2 depth:1}",
    )
    .unwrap();
    let tree = lowering.validate(&doc).unwrap();
    let a = tree[tree.roots[0]].class_id;
    let b = tree[tree.roots[1]].class_id;
    assert_ne!(a, b);
    assert_eq!(registry.classes()[a.0].name, "Derived");
    assert_eq!(registry.classes()[b.0].name, "Box");
    let scene = lowering.lower(&tree).unwrap();
    assert_eq!(scene.nodes()[0].position, [-2., 0., 1.]);
    assert_eq!(
        scene.nodes()[0].geometry,
        Primitive::Box { size: [1., 2., 3.] }
    );
    assert_eq!(scene.nodes()[1].position, [0.; 3]);
    assert_eq!(
        scene.nodes()[1].geometry,
        Primitive::Box { size: [3., 2., 1.] }
    );
}

#[test]
fn each_root_uses_its_own_class_property_order() {
    let registry = ClassRegistry::new(&[
        Class {
            parent: None,
            parameters: &[X, Y, Z, WIDTH, HEIGHT, DEPTH],
            ..BOX
        },
        Class {
            name: "Panel",
            parent: None,
            parameters: &[Z, DEPTH, Y, HEIGHT, WIDTH, X],
            ..BOX
        },
    ])
    .unwrap();
    let lowering = Lowering::bind_with(registry, Plan::bind_box).unwrap();
    let doc = puppet_parser::parse(
        "Box   { width:1 height:2 depth:3 y:1 }
         Panel { width:3 height:2 depth:1 x:-4 z:5 }",
    )
    .unwrap();
    let tree = lowering.validate(&doc).unwrap();
    let scene = lowering.lower(&tree).unwrap();
    let [cuboid, panel] = scene.nodes() else {
        panic!("expected a box followed by a panel");
    };
    assert_eq!(cuboid.position, [0., 1., 0.]);
    assert_eq!(cuboid.geometry, Primitive::Box { size: [1., 2., 3.] });
    assert_eq!(panel.position, [-4., 0., 5.]);
    assert_eq!(panel.geometry, Primitive::Box { size: [3., 2., 1.] });
}

#[test]
fn descendants_must_choose_a_conversion_and_account_for_all_properties() {
    const DERIVED: Class = Class {
        name: "Beveled",
        parent: Some(BOX.name),
        parameters: &[],
        ..BOX
    };
    const ROOT: Class = Class {
        parent: None,
        parameters: &[X, Y, Z, WIDTH, HEIGHT, DEPTH],
        ..BOX
    };
    let registry = ClassRegistry::new(&[ROOT, DERIVED]).unwrap();
    assert_eq!(
        Lowering::bind(registry).err(),
        Some(BindingError::UnsupportedClass("Beveled"))
    );

    const REQUIRED: Parameter = Parameter {
        name: "bevel",
        ..WIDTH
    };
    const OPTIONAL: Parameter = Parameter {
        name: "bevel",
        requirement: Requirement::Optional,
        ..X
    };
    for (case, parameters) in [("required", &[REQUIRED][..]), ("optional", &[OPTIONAL][..])] {
        let registry = ClassRegistry::new(&[
            ROOT,
            Class {
                parameters,
                ..DERIVED
            },
        ])
        .unwrap();
        assert_eq!(
            Lowering::bind_with(registry, Plan::bind_box).err(),
            Some(BindingError::UnhandledProperty {
                class: "Beveled",
                property: "bevel"
            }),
            "{case}"
        );
    }
}

#[test]
fn rejects_a_tree_from_another_registry_before_reading_property_slots() {
    fn bind(parameters: &'static [Parameter]) -> Lowering {
        let registry = ClassRegistry::new(&[Class {
            parent: None,
            parameters,
            ..BOX
        }])
        .unwrap();
        Lowering::bind(registry).unwrap()
    }
    let a = bind(&[Z, DEPTH, Y, HEIGHT, WIDTH, X]);
    let b = bind(&[X, Y, Z, WIDTH, HEIGHT, DEPTH]);
    let doc = puppet_parser::parse("Box { width:1 height:2 depth:3 x:-4 z:5 }").unwrap();
    let tree = a.validate(&doc).unwrap();
    assert_eq!(b.lower(&tree), Err(RegistryMismatch));
    let scene = a.lower(&tree).unwrap();
    assert_eq!(scene.nodes()[0].position, [-4., 0., 5.]);
    assert_eq!(
        scene.nodes()[0].geometry,
        Primitive::Box { size: [1., 2., 3.] }
    );
}

#[test]
fn box_geometry_checks_follow_inherited_slots_and_preserve_error_order() {
    let registry = ClassRegistry::new(&[
        Class {
            parent: None,
            parameters: &[DEPTH, X, Y, Z, WIDTH, HEIGHT],
            ..BOX
        },
        Class {
            name: "Panel",
            parent: Some(BOX.name),
            parameters: &[],
            ..BOX
        },
    ])
    .unwrap();
    let lowering = Lowering::bind_with(registry, Plan::bind_box).unwrap();
    let tiny = format!("0.{}1", "0".repeat(44));
    let source = format!(
        "Panel {{width:{tiny} x:{tiny} height:-2 depth:{tiny}}}
                          Panel {{depth:0 width:{tiny}}}"
    );
    let doc = puppet_parser::parse(&source).unwrap();
    let errors = lowering.analyze(&doc).unwrap_err();
    let expected = [
        ("width", tiny.as_str(), "too small to halve"),
        ("height", "-2", "must be positive"),
        ("depth", tiny.as_str(), "too small to halve"),
        ("depth", "0", "must be positive"),
        ("width", tiny.as_str(), "too small to halve"),
        ("height", "Panel", "Missing required property"),
    ];
    assert_eq!(errors.len(), expected.len(), "{errors:?}");
    for (error, (name, literal, reason)) in errors.iter().zip(expected) {
        assert_eq!(&source[error.span.into_range()], literal, "{name}");
        assert!(
            error.message.contains(name) && error.message.contains(reason),
            "{error:?}"
        );
    }
}

#[test]
fn box_dimensions_pass_generic_checks_before_geometry_validation() {
    const BOUNDED_WIDTH: Parameter = Parameter {
        constraints: &[
            Constraint::Gt(Value::Float(0.)),
            Constraint::Lte(Value::Float(f32::from_bits(2))),
        ],
        ..WIDTH
    };
    let registry = ClassRegistry::new(&[Class {
        parent: None,
        parameters: &[X, Y, Z, BOUNDED_WIDTH, HEIGHT, DEPTH],
        ..BOX
    }])
    .unwrap();
    let lowering = Lowering::bind(registry).unwrap();
    let tiny = format!("0.{}1", "0".repeat(44));
    let doc = puppet_parser::parse(&format!("Box {{width:{tiny} height:1 depth:1}}")).unwrap();
    let tree = crate::semantic::validate(&doc, &lowering.registry, |_, _, _, _| None, |_, _, _| {})
        .unwrap();
    let width = lowering.registry.get("Box").unwrap().slot("width").unwrap();
    assert_eq!(
        tree.properties(tree.roots[0])[width].unwrap().value(),
        Value::Float(f32::from_bits(1))
    );
    let errors = lowering.analyze(&doc).unwrap_err();
    assert_eq!(errors.len(), 1);
    assert!(errors[0].label.contains("half"));
}

#[test]
fn cylinder_binding_requires_nonnegative_radii_and_bounded_segments() {
    const BAD_RADIUS: Parameter = Parameter {
        constraints: &[],
        ..RADIUS_TOP
    };
    const BAD_COUNT: Parameter = Parameter {
        constraints: &[],
        ..SEGMENTS
    };
    for parameters in [
        &[X, Y, Z, HEIGHT, BAD_RADIUS, RADIUS_BOTTOM, SEGMENTS],
        &[Z, HEIGHT, RADIUS_TOP, X, Y, RADIUS_BOTTOM, BAD_COUNT],
    ] {
        let registry = ClassRegistry::new(&[Class {
            parent: None,
            parameters,
            ..CYLINDER
        }])
        .unwrap();
        assert_eq!(
            Lowering::bind(registry).err(),
            Some(BindingError::IncompatiblePrimitive("Cylinder"))
        );
    }
}

#[test]
fn cylinder_binding_accepts_equivalent_bounds_and_reordered_slots() {
    const COUNT: Parameter = Parameter {
        constraints: &[
            Constraint::Lt(Value::Int(257)),
            Constraint::Gt(Value::Int(2)),
        ],
        ..SEGMENTS
    };
    const TOP: Parameter = Parameter {
        constraints: &[Constraint::Gt(Value::Float(0.0_f32.next_down()))],
        ..RADIUS_TOP
    };
    let registry = ClassRegistry::new(&[Class {
        parent: None,
        parameters: &[COUNT, RADIUS_BOTTOM, X, HEIGHT, Z, TOP, Y],
        ..CYLINDER
    }])
    .unwrap();
    let lowering = Lowering::bind(registry).unwrap();
    let doc = puppet_parser::parse("Cylinder {height:3 radius_top:0 radius_bottom:2 y:1}").unwrap();
    let scene = lowering.analyze(&doc).unwrap().into_scene();
    assert_eq!(scene.nodes()[0].position, [0., 1., 0.]);
    assert_eq!(
        scene.nodes()[0].geometry,
        Primitive::Cylinder {
            radius_top: 0.,
            radius_bottom: 2.,
            height: 3.,
            segments: 32
        }
    );
}

#[test]
fn missing_geometry_lists_concrete_primitives_in_both_diagnostics() {
    use crate::classes::{MATERIAL, PRIMITIVE};

    let registry = ClassRegistry::new(&[
        Class {
            parent: None,
            parameters: &[X, Y, Z],
            ..PRIMITIVE
        },
        BOX,
        CYLINDER,
        Class {
            parent: None,
            ..MATERIAL
        },
        Class {
            name: "Panel",
            parent: Some(BOX.name),
            parameters: &[],
            ..BOX
        },
    ])
    .unwrap();
    let lowering = Lowering::bind_with(registry, |class| match class.name {
        "Panel" => Plan::bind_box(class),
        _ => Plan::bind(class),
    })
    .unwrap();

    for source in ["", "Material paint {}"] {
        let doc = puppet_parser::parse(source).unwrap();
        let errors = lowering.analyze(&doc).unwrap_err();
        assert_eq!(errors.len(), 1, "{source:?}: {errors:?}");
        let error = &errors[0];
        assert_eq!(
            error.code,
            puppet_parser::DiagnosticCode::MissingDeclaration,
            "{source:?}"
        );
        assert!(
            error.message.ends_with("Box, Cylinder, or Panel"),
            "{source:?}: {error:?}"
        );
    }
}

#[test]
fn rejects_incompatible_material_slots_before_lowering() {
    use crate::classes::{ALBEDO_COLOR, MATERIAL, MATERIAL_REF};

    for (scenario, parameters) in [
        ("missing albedo_color", &[][..]),
        (
            "optional albedo_color without a default",
            &[Parameter {
                requirement: Requirement::Optional,
                ..ALBEDO_COLOR
            }],
        ),
    ] {
        let registry = ClassRegistry::new(&[Class {
            parent: None,
            parameters,
            ..MATERIAL
        }])
        .expect(scenario);
        assert_eq!(
            Lowering::bind(registry).err(),
            Some(BindingError::IncompatibleMaterial),
            "{scenario}"
        );
    }
    let registry = ClassRegistry::new(&[Class {
        parent: None,
        parameters: &[
            X,
            Y,
            Z,
            WIDTH,
            HEIGHT,
            DEPTH,
            Parameter {
                kind: Type::Float,
                ..MATERIAL_REF
            },
        ],
        ..BOX
    }])
    .unwrap();
    assert_eq!(
        Lowering::bind(registry).err(),
        Some(BindingError::IncompatiblePrimitive("Box")),
        "material declared as Float instead of Ref<Material>"
    );
}

#[test]
fn round_shapes_require_positive_radii_and_compatible_height_and_segments() {
    use crate::classes::{CAPSULE, RADIUS, SPHERE};
    const ZERO_ALLOWED: Parameter = Parameter {
        name: RADIUS.name,
        ..RADIUS_TOP
    };
    const UNBOUNDED: Parameter = Parameter {
        constraints: &[],
        ..SEGMENTS
    };
    const OPTIONAL: Parameter = Parameter {
        requirement: Requirement::Optional,
        ..HEIGHT
    };
    for (shape, parameters) in [
        (SPHERE, &[X, Y, Z, ZERO_ALLOWED, SEGMENTS][..]),
        (SPHERE, &[X, Y, Z, RADIUS, UNBOUNDED]),
        (CAPSULE, &[X, Y, Z, RADIUS, OPTIONAL, SEGMENTS]),
    ] {
        let registry = ClassRegistry::new(&[Class {
            parent: None,
            parameters,
            ..shape
        }])
        .unwrap();
        assert_eq!(
            Lowering::bind(registry).err(),
            Some(BindingError::IncompatiblePrimitive(shape.name)),
            "{}",
            shape.name
        );
    }
}
