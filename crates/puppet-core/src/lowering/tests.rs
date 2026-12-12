use super::*;
use crate::{constraints::Constraint, parameter::Parameter, registry::Class, types::Value};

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
    const INVALID: &[(&str, &[Parameter])] = &[
        ("missing position", &[WIDTH, HEIGHT, DEPTH]),
        ("missing width", &[POSITION, HEIGHT, DEPTH]),
        ("missing height", &[POSITION, WIDTH, DEPTH]),
        ("missing depth", &[POSITION, WIDTH, HEIGHT]),
        (
            "optional height",
            &[
                POSITION,
                WIDTH,
                Parameter {
                    requirement: Requirement::Optional,
                    ..HEIGHT
                },
                DEPTH,
            ],
        ),
        (
            "optional position",
            &[
                Parameter {
                    requirement: Requirement::Optional,
                    ..POSITION
                },
                WIDTH,
                HEIGHT,
                DEPTH,
            ],
        ),
        (
            "missing half-extent check",
            &[
                POSITION,
                Parameter {
                    constraints: &[Constraint::Positive],
                    ..WIDTH
                },
                HEIGHT,
                DEPTH,
            ],
        ),
        (
            "missing positivity",
            &[
                POSITION,
                WIDTH,
                HEIGHT,
                Parameter {
                    constraints: &[Constraint::BoxHalfExtent],
                    ..DEPTH
                },
            ],
        ),
        (
            "vector width",
            &[
                POSITION,
                Parameter {
                    kind: Type::Vec3,
                    constraints: &[],
                    ..WIDTH
                },
                HEIGHT,
                DEPTH,
            ],
        ),
        (
            "defaulted height",
            &[
                POSITION,
                WIDTH,
                Parameter {
                    requirement: Requirement::Default(Value::Float(1.)),
                    ..HEIGHT
                },
                DEPTH,
            ],
        ),
        (
            "scalar position",
            &[
                Parameter {
                    name: POSITION.name,
                    ..WIDTH
                },
                WIDTH,
                HEIGHT,
                DEPTH,
            ],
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
            Some(BindingError::IncompatibleBox("Box")),
            "{reason}"
        );
    }
    let registry = ClassRegistry::new(&[Class {
        parent: None,
        parameters: &[POSITION, WIDTH, HEIGHT, DEPTH],
        children: &["Box"],
        ..BOX
    }])
    .unwrap();
    assert_eq!(
        Lowering::bind(registry).err(),
        Some(BindingError::IncompatibleBox("Box")),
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
            parameters: &[DEPTH, HEIGHT, WIDTH, POSITION],
            ..BOX
        },
    ])
    .unwrap();
    let lowering = Lowering::bind_with(registry, |class| match class.name {
        "Derived" => Plan::bind_box(class),
        _ => Plan::bind(class),
    })
    .unwrap();
    let registry = lowering.registry();
    let doc = puppet_parser::parse(
        "Derived a {position:[-2,0,1] width:1 height:2 depth:3}
         Box {width:3 height:2 depth:1}",
    )
    .unwrap();
    let tree = crate::semantic::validate(&doc, registry).unwrap();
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
            parameters: &[POSITION, WIDTH, HEIGHT, DEPTH],
            ..BOX
        },
        Class {
            name: "Panel",
            parent: None,
            parameters: &[DEPTH, HEIGHT, WIDTH, POSITION],
            ..BOX
        },
    ])
    .unwrap();
    let lowering = Lowering::bind_with(registry, Plan::bind_box).unwrap();
    let doc = puppet_parser::parse(
        "Box   { width:1 height:2 depth:3 position:[0,1,0] }
         Panel { width:3 height:2 depth:1 position:[-4,0,5] }",
    )
    .unwrap();
    let tree = crate::semantic::validate(&doc, lowering.registry()).unwrap();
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
        parameters: &[POSITION, WIDTH, HEIGHT, DEPTH],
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
        ..POSITION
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
    let a = bind(&[DEPTH, HEIGHT, WIDTH, POSITION]);
    let b = bind(&[POSITION, WIDTH, HEIGHT, DEPTH]);
    let doc = puppet_parser::parse("Box { width:1 height:2 depth:3 position:[-4,0,5] }").unwrap();
    let tree = crate::semantic::validate(&doc, a.registry()).unwrap();
    assert_eq!(b.lower(&tree), Err(RegistryMismatch));
    let scene = a.lower(&tree).unwrap();
    assert_eq!(scene.nodes()[0].position, [-4., 0., 5.]);
    assert_eq!(
        scene.nodes()[0].geometry,
        Primitive::Box { size: [1., 2., 3.] }
    );
}
