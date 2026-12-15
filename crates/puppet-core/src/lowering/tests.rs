use super::*;
use crate::{
    Transform,
    classes::{
        BOX, CYLINDER, DEPTH, HEIGHT, POSITION, RADIUS_BOTTOM, RADIUS_TOP, ROTATION, SCALE,
        SEGMENTS, SMOOTH_FACES, SPATIAL, WIDTH,
    },
    constraints::Constraint,
    parameter::{Parameter, Requirement},
    registry::Class,
    types::Type,
};
use glam::vec3;

const SPATIAL_ROOT: Class = Class {
    parent: None,
    ..SPATIAL
};
const SPATIAL_BOX: Class = Class {
    parent: Some(SPATIAL.name),
    parameters: &[WIDTH, HEIGHT, DEPTH],
    ..BOX
};
const REORDERED: &[Parameter] = &[
    SCALE[1],
    POSITION[2],
    DEPTH,
    ROTATION[0],
    SCALE[0],
    POSITION[1],
    HEIGHT,
    ROTATION[2],
    WIDTH,
    POSITION[0],
    SCALE[2],
    ROTATION[1],
];

fn bind_spatial_or_box(class: &ResolvedClass) -> Result<Plan, BindingError> {
    match class.name {
        "Spatial" => Plan::bind(class),
        _ => Plan::bind_box(class),
    }
}

#[test]
fn every_builtin_rejects_extra_properties_regardless_of_omission_rules() {
    let registry = ClassRegistry::new(crate::classes::BUILTINS).unwrap();
    for original in registry.classes() {
        for (case, requirement) in [
            ("required", Requirement::Required),
            ("optional", Requirement::Optional),
            ("defaulted", Requirement::Default(Value::Float(1.))),
        ] {
            let mut class = original.clone();
            class.parameters.insert(
                0,
                Parameter {
                    name: "unused",
                    requirement,
                    ..WIDTH
                },
            );
            assert_eq!(
                Plan::bind(&class).err(),
                Some(BindingError::UnhandledProperty {
                    class: class.name,
                    property: "unused"
                }),
                "{} must account for the {case} slot",
                class.name
            );
        }
    }
}

#[test]
fn spatial_and_animation_plans_require_their_declared_slots_in_any_order() {
    use crate::classes::{ANIMATION, TRACK};
    let registry = ClassRegistry::new(crate::classes::BUILTINS).unwrap();
    for (name, error) in [
        (SPATIAL.name, BindingError::IncompatibleGroup(SPATIAL.name)),
        (
            ANIMATION.name,
            BindingError::IncompatibleAnimation(ANIMATION.name),
        ),
        (TRACK.name, BindingError::IncompatibleAnimation(TRACK.name)),
    ] {
        let mut class = registry.get(name).unwrap().clone();
        class.parameters.reverse();
        assert!(Plan::bind(&class).is_ok(), "reordered {name}");
        class.parameters.pop();
        assert_eq!(
            Plan::bind(&class).err(),
            Some(error),
            "missing slot on {name}"
        );
    }
}

#[test]
fn rejects_unmapped_objects_before_lowering() {
    let registry = ClassRegistry::new(&[Class {
        name: "Container",
        parent: None,
        parameters: &[],
    }])
    .unwrap();
    assert_eq!(
        Lowering::bind(registry).err(),
        Some(BindingError::UnsupportedClass("Container"))
    );
}

#[test]
fn prism_binding_rejects_an_unbounded_ridge_or_optional_length() {
    use crate::classes::{LEFT_TO_RIGHT, PRISM};
    const UNBOUNDED: Parameter = Parameter {
        constraints: &[],
        ..LEFT_TO_RIGHT
    };
    const OPTIONAL: Parameter = Parameter {
        requirement: Requirement::Optional,
        ..DEPTH
    };
    for (case, parameters) in [
        ("unbounded ridge", &[WIDTH, HEIGHT, DEPTH, UNBOUNDED]),
        ("optional depth", &[WIDTH, HEIGHT, OPTIONAL, LEFT_TO_RIGHT]),
    ] {
        let registry = ClassRegistry::new(&[
            SPATIAL_ROOT,
            Class {
                parent: Some(SPATIAL.name),
                parameters,
                ..PRISM
            },
        ])
        .unwrap();
        assert_eq!(
            Lowering::bind(registry).err(),
            Some(BindingError::IncompatiblePrimitive("Prism")),
            "{case}"
        );
    }
}

#[test]
fn rejects_incompatible_box_declarations_at_binding_time() {
    const fn with_width(width: Parameter) -> [Parameter; 3] {
        [width, HEIGHT, DEPTH]
    }
    const INVALID: &[(&str, &[Parameter])] = &[
        ("missing width", &[HEIGHT, DEPTH]),
        ("missing height", &[WIDTH, DEPTH]),
        ("missing depth", &[WIDTH, HEIGHT]),
        (
            "optional width",
            &with_width(Parameter {
                requirement: Requirement::Optional,
                ..WIDTH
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
        let registry = ClassRegistry::new(&[
            SPATIAL_ROOT,
            Class {
                parameters,
                ..SPATIAL_BOX
            },
        ])
        .unwrap();
        assert_eq!(
            Lowering::bind(registry).err(),
            Some(BindingError::IncompatiblePrimitive("Box")),
            "{reason}"
        );
    }
}

#[test]
fn every_transform_axis_must_bind_with_its_declared_default_and_constraints() {
    let registry = ClassRegistry::new(&[SPATIAL_ROOT, SPATIAL_BOX]).unwrap();
    let cuboid = registry.get("Box").unwrap();
    for axis in SPATIAL.parameters {
        let index = cuboid.slot(axis.name).unwrap();
        let mut class = cuboid.clone();
        class.parameters.remove(index);
        assert_eq!(
            Plan::bind(&class).err(),
            Some(BindingError::IncompatiblePrimitive("Box")),
            "missing {}",
            axis.name
        );
    }
    for invalid in [
        Parameter {
            requirement: Requirement::Optional,
            ..POSITION[0]
        },
        Parameter {
            kind: Type::Int,
            requirement: Requirement::Default(Value::Int(0)),
            ..ROTATION[1]
        },
        Parameter {
            constraints: &[],
            ..SCALE[2]
        },
        Parameter {
            requirement: Requirement::Default(Value::Float(2.)),
            ..SCALE[0]
        },
    ] {
        let mut class = cuboid.clone();
        class.parameters[cuboid.slot(invalid.name).unwrap()] = invalid;
        assert_eq!(
            Plan::bind(&class).err(),
            Some(BindingError::IncompatiblePrimitive("Box")),
            "incompatible {}",
            invalid.name
        );
    }
}

#[test]
fn distinct_class_ids_can_share_box_lowering_with_reordered_properties() {
    let registry = ClassRegistry::new(&[
        Class {
            name: "Object",
            parent: None,
            parameters: &[],
        },
        Class {
            name: "Derived",
            parent: Some(BOX.name),
            parameters: &[],
        },
        Class {
            parent: Some("Object"),
            parameters: REORDERED,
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
        "Derived a {position_z:1 position_x:-2 width:1 height:2 depth:3}
         Box {width:3 height:2 depth:1}",
    )
    .unwrap();
    let tree = lowering.validate(&doc).unwrap();
    let a = tree[tree.roots[0]].class_id;
    let b = tree[tree.roots[1]].class_id;
    assert_ne!(a, b);
    assert_eq!(registry.classes()[a.0].name, "Derived");
    assert_eq!(registry.classes()[b.0].name, "Box");
    let scene = lowering.lower(&tree, &tree.roots, vec![]).unwrap();
    assert_eq!(scene.nodes()[0].transform.position, vec3(-2., 0., 1.));
    assert_eq!(
        *scene.nodes()[0].geometry().unwrap(),
        Primitive::Box {
            size: vec3(1., 2., 3.)
        }
    );
    assert_eq!(scene.nodes()[1].transform.position, vec3(0., 0., 0.));
    assert_eq!(
        *scene.nodes()[1].geometry().unwrap(),
        Primitive::Box {
            size: vec3(3., 2., 1.)
        }
    );
}

#[test]
fn each_root_uses_its_own_class_property_order() {
    let registry = ClassRegistry::new(&[
        SPATIAL_ROOT,
        SPATIAL_BOX,
        Class {
            name: "Panel",
            parent: None,
            parameters: REORDERED,
        },
    ])
    .unwrap();
    let lowering = Lowering::bind_with(registry, bind_spatial_or_box).unwrap();
    let doc = puppet_parser::parse(
        "Box   { width:1 height:2 depth:3 position_y:1 }
         Panel { width:3 height:2 depth:1 position_x:-4 position_z:5 rotation_y:-65 scale_z:2 }",
    )
    .unwrap();
    let tree = lowering.validate(&doc).unwrap();
    let scene = lowering.lower(&tree, &tree.roots, vec![]).unwrap();
    let [cuboid, panel] = scene.nodes() else {
        panic!("expected a box followed by a panel");
    };
    assert_eq!(cuboid.transform.position, vec3(0., 1., 0.));
    assert_eq!(
        *cuboid.geometry().unwrap(),
        Primitive::Box {
            size: vec3(1., 2., 3.)
        }
    );
    assert_eq!(
        panel.transform,
        Transform {
            position: vec3(-4., 0., 5.),
            rotation: vec3(0., -65., 0.),
            scale: vec3(1., 1., 2.)
        },
        "reordered transform slots"
    );
    assert_eq!(
        *panel.geometry().unwrap(),
        Primitive::Box {
            size: vec3(3., 2., 1.)
        }
    );
}

#[test]
fn descendants_must_choose_a_conversion_and_account_for_all_properties() {
    const DERIVED: Class = Class {
        name: "Beveled",
        parent: Some(BOX.name),
        parameters: &[],
    };
    let registry = ClassRegistry::new(&[SPATIAL_ROOT, SPATIAL_BOX, DERIVED]).unwrap();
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
        ..POSITION[0]
    };
    for (case, parameters) in [("required", &[REQUIRED][..]), ("optional", &[OPTIONAL][..])] {
        let registry = ClassRegistry::new(&[
            SPATIAL_ROOT,
            SPATIAL_BOX,
            Class {
                parameters,
                ..DERIVED
            },
        ])
        .unwrap();
        assert_eq!(
            Lowering::bind_with(registry, bind_spatial_or_box).err(),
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
    let a = bind(REORDERED);
    let b = Lowering::bind(ClassRegistry::new(&[SPATIAL_ROOT, SPATIAL_BOX]).unwrap()).unwrap();
    let doc = puppet_parser::parse("Box { width:1 height:2 depth:3 position_x:-4 position_z:5 }")
        .unwrap();
    let tree = a.validate(&doc).unwrap();
    assert_eq!(b.lower(&tree, &tree.roots, vec![]), Err(RegistryMismatch));
    let scene = a.lower(&tree, &tree.roots, vec![]).unwrap();
    assert_eq!(scene.nodes()[0].transform.position, vec3(-4., 0., 5.));
    assert_eq!(
        *scene.nodes()[0].geometry().unwrap(),
        Primitive::Box {
            size: vec3(1., 2., 3.)
        }
    );
}

#[test]
fn box_geometry_checks_follow_inherited_slots_and_preserve_error_order() {
    let registry = ClassRegistry::new(&[
        Class {
            parent: None,
            parameters: REORDERED,
            ..BOX
        },
        Class {
            name: "Panel",
            parent: Some(BOX.name),
            parameters: &[],
        },
    ])
    .unwrap();
    let lowering = Lowering::bind_with(registry, bind_spatial_or_box).unwrap();
    let tiny = format!("0.{}1", "0".repeat(44));
    let source = format!(
        "Panel {{width:{tiny} position_x:{tiny} height:-2 depth:{tiny}}}
                          Panel {{depth:0 width:{tiny}}}"
    );
    let doc = puppet_parser::parse(&source).unwrap();
    let errors = lowering.analyze_scene(&doc).unwrap_err();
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
    let registry = ClassRegistry::new(&[
        SPATIAL_ROOT,
        Class {
            parameters: &[BOUNDED_WIDTH, HEIGHT, DEPTH],
            ..SPATIAL_BOX
        },
    ])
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
    let errors = lowering.analyze_scene(&doc).unwrap_err();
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
        &[HEIGHT, BAD_RADIUS, RADIUS_BOTTOM, SEGMENTS, SMOOTH_FACES],
        &[HEIGHT, RADIUS_TOP, RADIUS_BOTTOM, BAD_COUNT, SMOOTH_FACES],
    ] {
        let registry = ClassRegistry::new(&[
            SPATIAL_ROOT,
            Class {
                parent: Some(SPATIAL.name),
                parameters,
                ..CYLINDER
            },
        ])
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
    let registry = ClassRegistry::new(&[
        SPATIAL_ROOT,
        Class {
            parent: Some(SPATIAL.name),
            parameters: &[COUNT, SMOOTH_FACES, RADIUS_BOTTOM, HEIGHT, TOP],
            ..CYLINDER
        },
    ])
    .unwrap();
    let lowering = Lowering::bind(registry).unwrap();
    let doc = puppet_parser::parse("Cylinder {height:3 radius_top:0 radius_bottom:2 position_y:1}")
        .unwrap();
    let scene = lowering.analyze_scene(&doc).unwrap().into_scene();
    assert_eq!(scene.nodes()[0].transform.position, vec3(0., 1., 0.));
    assert_eq!(
        *scene.nodes()[0].geometry().unwrap(),
        Primitive::Cylinder {
            radius_top: 0.,
            radius_bottom: 2.,
            height: 3.,
            segments: 32,
            smooth_faces: true,
        }
    );
}

#[test]
fn missing_geometry_lists_shapes_by_conversion_plan() {
    use crate::classes::MATERIAL;
    let registry = ClassRegistry::new(&[
        SPATIAL_ROOT,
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
        let errors = lowering.analyze_scene(&doc).unwrap_err();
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
    use crate::classes::{
        ALBEDO_COLOR, ALBEDO_TEXTURE, MATERIAL, MATERIAL_REF, METALLIC, METALLIC_TEXTURE,
        ROUGHNESS, ROUGHNESS_TEXTURE,
    };

    for (scenario, parameters) in [
        (
            "missing albedo_color",
            &[
                METALLIC,
                ROUGHNESS,
                ALBEDO_TEXTURE,
                METALLIC_TEXTURE,
                ROUGHNESS_TEXTURE,
            ][..],
        ),
        (
            "optional albedo_color without a default",
            &[
                Parameter {
                    requirement: Requirement::Optional,
                    ..ALBEDO_COLOR
                },
                METALLIC,
                ROUGHNESS,
                ALBEDO_TEXTURE,
                METALLIC_TEXTURE,
                ROUGHNESS_TEXTURE,
            ],
        ),
        (
            "unbounded metallic",
            &[
                ALBEDO_COLOR,
                Parameter {
                    constraints: &[],
                    ..METALLIC
                },
                ROUGHNESS,
                ALBEDO_TEXTURE,
                METALLIC_TEXTURE,
                ROUGHNESS_TEXTURE,
            ],
        ),
        (
            "wrong roughness default",
            &[
                ALBEDO_COLOR,
                METALLIC,
                Parameter {
                    requirement: METALLIC.requirement,
                    ..ROUGHNESS
                },
                ALBEDO_TEXTURE,
                METALLIC_TEXTURE,
                ROUGHNESS_TEXTURE,
            ],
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
    let registry = ClassRegistry::new(&[
        SPATIAL_ROOT,
        Class {
            parent: Some(SPATIAL.name),
            parameters: &[
                WIDTH,
                HEIGHT,
                DEPTH,
                Parameter {
                    kind: Type::Float,
                    ..MATERIAL_REF
                },
            ],
            ..BOX
        },
    ])
    .unwrap();
    assert_eq!(
        Lowering::bind(registry).err(),
        Some(BindingError::IncompatiblePrimitive("Box")),
        "material declared as Float instead of Ref<Material>"
    );
}

#[test]
fn round_shapes_require_positive_radii_and_compatible_height_and_segments() {
    use crate::classes::{CAPSULE, RADIUS, RADIUS_INNER, RADIUS_OUTER, SPHERE, TORUS};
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
        (SPHERE, &[ZERO_ALLOWED, SEGMENTS, SMOOTH_FACES][..]),
        (SPHERE, &[RADIUS, UNBOUNDED, SMOOTH_FACES]),
        (CAPSULE, &[RADIUS, OPTIONAL, SEGMENTS, SMOOTH_FACES]),
        (
            TORUS,
            &[RADIUS_INNER, RADIUS_OUTER, UNBOUNDED, SMOOTH_FACES],
        ),
        (
            TORUS,
            &[
                Parameter {
                    name: RADIUS_INNER.name,
                    ..ZERO_ALLOWED
                },
                RADIUS_OUTER,
                SEGMENTS,
                SMOOTH_FACES,
            ],
        ),
    ] {
        let registry = ClassRegistry::new(&[
            SPATIAL_ROOT,
            Class {
                parent: Some(SPATIAL.name),
                parameters,
                ..shape
            },
        ])
        .unwrap();
        assert_eq!(
            Lowering::bind(registry).err(),
            Some(BindingError::IncompatiblePrimitive(shape.name)),
            "{}",
            shape.name
        );
    }
}

#[test]
fn polygon_binding_requires_nested_numeric_arrays() {
    use crate::classes::{EXTRUDED_POLYGON, POINTS};
    let registry = ClassRegistry::new(&[
        SPATIAL_ROOT,
        Class {
            parent: Some(SPATIAL.name),
            parameters: &[
                HEIGHT,
                Parameter {
                    kind: Type::Array(&Type::Float),
                    ..POINTS
                },
            ],
            ..EXTRUDED_POLYGON
        },
    ])
    .unwrap();
    assert_eq!(
        Lowering::bind(registry).err(),
        Some(BindingError::IncompatiblePrimitive("ExtrudedPolygon"))
    );
}

#[test]
fn every_builtin_shape_accepts_an_optional_material_and_inherits_spatial_properties() {
    let lowering = &*crate::BUILTINS;
    for class in lowering.registry.classes() {
        let name = class.name;
        if !lowering.plan(class.id).has_geometry() {
            assert!(class.slot("material").is_none(), "{name} has no surface");
            continue;
        }
        assert!(class.is_a("Spatial"), "{name} must be spatial");
        let Some(slot) = class.slot("material") else {
            panic!("{name} must accept a material");
        };
        let parameter = class.parameters[slot];
        assert_eq!(
            parameter.kind,
            Type::Ref("Material"),
            "{name} material type"
        );
        assert!(
            matches!(parameter.requirement, Requirement::Optional),
            "{name} material omission"
        );
    }
}

#[test]
fn a_box_can_bind_dimensions_inherited_from_another_shape() {
    let registry = ClassRegistry::new(&[
        SPATIAL_ROOT,
        Class {
            name: "Solid",
            parent: Some(SPATIAL.name),
            parameters: &[WIDTH, HEIGHT, DEPTH],
        },
        Class {
            parent: Some("Solid"),
            parameters: &[],
            ..BOX
        },
    ])
    .unwrap();
    let lowering = Lowering::bind_with(registry, bind_spatial_or_box).unwrap();
    let doc = puppet_parser::parse("Box {width:1 height:2 depth:3}").unwrap();
    let scene = lowering.analyze_scene(&doc).unwrap().into_scene();
    assert_eq!(
        scene.nodes()[0].geometry(),
        Some(&Primitive::Box {
            size: vec3(1., 2., 3.)
        }),
        "the box consumes all three inherited dimensions"
    );
}
