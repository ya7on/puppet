use super::*;
use crate::{
    parameter::{Parameter, ParameterValue},
    registry::Class,
};

#[test]
fn rejects_unmapped_objects_before_lowering() {
    let registry = ClassRegistry::new(&[Class {
        name: "container",
        parent: None,
        kind: ClassKind::Concrete,
        parameters: &[],
        children: &[],
    }])
    .unwrap();
    assert_eq!(
        Lowering::bind(&registry).err(),
        Some(BindingError::UnsupportedClass("container"))
    );
}

#[test]
fn rejects_incompatible_box_declarations_at_binding_time() {
    const INVALID: &[(&str, &[Parameter])] = &[
        ("missing position", &[SIZE]),
        ("missing size", &[POSITION]),
        (
            "unconstrained size",
            &[
                POSITION,
                Parameter {
                    kind: ParameterType::Vec3,
                    ..SIZE
                },
            ],
        ),
        (
            "optional size",
            &[
                POSITION,
                Parameter {
                    requirement: Requirement::Optional(ParameterValue::Vec3([1.; 3])),
                    ..SIZE
                },
            ],
        ),
        (
            "constrained position",
            &[
                Parameter {
                    name: POSITION.name,
                    ..SIZE
                },
                SIZE,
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
            Lowering::bind(&registry).err(),
            Some(BindingError::IncompatibleBox("box")),
            "{reason}"
        );
    }
    let registry = ClassRegistry::new(&[Class {
        parent: None,
        parameters: &[POSITION, SIZE],
        children: &["box"],
        ..BOX
    }])
    .unwrap();
    assert_eq!(
        Lowering::bind(&registry).err(),
        Some(BindingError::IncompatibleBox("box")),
        "unsupported children"
    );
}

#[test]
fn distinct_class_ids_can_share_box_lowering_with_reordered_properties() {
    let registry = ClassRegistry::new(&[
        Class {
            name: "object",
            parent: None,
            kind: ClassKind::Abstract,
            parameters: &[],
            children: &[],
        },
        Class {
            name: "derived",
            parent: Some(BOX.name),
            parameters: &[],
            ..BOX
        },
        Class {
            parent: Some("object"),
            parameters: &[SIZE, POSITION],
            ..BOX
        },
    ])
    .unwrap();
    let lowering = Lowering::bind(&registry).unwrap();
    let doc = puppet_parser::parse("derived a {position:[-2,0,1] size:[1,2,3]} box {size:[3,2,1]}")
        .unwrap();
    let tree = crate::semantic::validate(&doc, &registry).unwrap();
    let a = tree[tree.roots[0]].class_id;
    let b = tree[tree.roots[1]].class_id;
    assert_ne!(a, b);
    assert_eq!(registry.classes()[a.0].name, "derived");
    assert_eq!(registry.classes()[b.0].name, "box");
    let scene = lowering.lower(&tree);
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
