use puppet_core::{TransformProperty, analyze};
use puppet_parser::{DiagnosticCode, parse};

#[test]
fn forward_tracks_merge_independent_times_and_keep_local_defaults() {
    let doc = parse(
        r#"
        Animation jump {
            tracks:[horizontal vertical]
            Track ignored {target:ball parameter:"scale_y" keys:[[0 5]]}
        }
        Track horizontal { keys:[[1 2][3 6]] target:ball parameter:"position_x" }
        Object group {
            Track vertical {target:ball parameter:"position_y" keys:[[0 0][2 2][4 0]]}
            Spatial root { position_z:9 Sphere ball {radius:1 position_z:7} }
        }
        Animation rise { tracks:[vertical] }
    "#,
    )
    .unwrap();
    let scene = analyze(&doc).unwrap().into_scene();
    let [jump, rise] = scene.animations() else {
        panic!("expected two animations")
    };
    assert_eq!(jump.name.as_deref(), Some("jump"), "source order");
    let [channel] = jump.channels.as_slice() else {
        panic!("only two listed axes share one channel")
    };
    assert_eq!(channel.target.index(), 1, "ball under root");
    assert_eq!(
        channel.property,
        TransformProperty::Position,
        "local translation"
    );
    let samples: Vec<_> = channel.keys.iter().map(|k| (k.time, k.value)).collect();
    assert_eq!(
        samples,
        [
            (0., [2., 0., 7.]),
            (1., [2., 1., 7.]),
            (2., [4., 2., 7.]),
            (3., [6., 1., 7.]),
            (4., [6., 0., 7.])
        ],
        "clamp ends, interpolate inside"
    );
    assert_eq!(
        rise.channels[0].keys[1].value,
        [0., 2., 7.],
        "shared track uses the original base"
    );
}

#[test]
fn nested_tracks_neither_join_an_animation_nor_interrupt_spatial_parentage() {
    let doc = parse(
        r#"Spatial parent {
        Animation { tracks:[resize]
            Track {target:pivot parameter:"rotation_z" keys:[[0 60]]
                Spatial pivot { Sphere {radius:1} }
            }
        }
    }
    Track resize { target:pivot parameter:"scale_z" keys:[[1 2]] }"#,
    )
    .unwrap();
    let scene = analyze(&doc).unwrap().into_scene().into_meshes();
    assert_eq!(scene.nodes()[0].children[0].index(), 1, "pivot parent");
    let animation = &scene.animations()[0];
    assert_eq!(animation.name, None, "anonymous animation");
    assert_eq!(animation.channels.len(), 1, "explicit membership only");
    assert_eq!(
        animation.channels[0].keys[0].value,
        [1., 1., 2.],
        "single scale key"
    );
}

fn reject(fragment: &str, reason: &str, at: &str) {
    let source = format!("Sphere ball {{radius:1}} {fragment}");
    let errors = analyze(&parse(&source).unwrap()).unwrap_err();
    let err = &errors[0];
    assert_eq!(err.code, DiagnosticCode::InvalidValue, "{fragment}");
    assert!(err.message.contains(reason), "{fragment} {errors:?}");
    assert_eq!(&source[err.span.into_range()], at, "{fragment}");
}

#[test]
fn invalid_times_values_and_container_shapes_mark_the_offending_literal() {
    for (keys, reason, at) in [
        ("[]", "Empty", "[]"),
        ("[1]", "array", "1"),
        ("[[0]]", "pair", "[0]"),
        ("[[0 1 2]]", "pair", "[0 1 2]"),
        ("[[-1 0]]", "Negative", "-1"),
        ("[[1 2][0 3]]", "increase", "0"),
        ("[[1 2][1.00000001 3]]", "increase", "1.00000001"),
        ("[[#FF0000 0]]", "time", "#FF0000"),
        ("[[1 #FFFFFF]]", "position_y", "#FFFFFF"),
        ("[[1 [2 3]]]", "position_y", "[2 3]"),
        ("[[0 ball]]", "position_y", "ball"),
        (r#"[[0 "hi"]]"#, "position_y", r#""hi""#),
    ] {
        reject(
            &format!(r#"Track {{target:ball parameter:"position_y" keys:{keys}}}"#),
            reason,
            at,
        );
    }
}

#[test]
fn target_schema_and_animation_membership_are_checked() {
    reject(
        r#"Track {target:ball parameter:"scale_x" keys:[[0 0]]}"#,
        "positive",
        "0",
    );
    reject(
        r#"Track {target:ball parameter:"size" keys:[[0 1]]}"#,
        "Unknown property",
        r#""size""#,
    );
    reject(
        r#"Track {target:ball parameter:"radius" keys:[[0 1]]}"#,
        "Cannot animate",
        r#""radius""#,
    );
    reject(
        r#"Track {target:ball parameter:position_x keys:[[0 1]]}"#,
        "string",
        "position_x",
    );
    reject(
        r#"Track {target:absent parameter:"rotation_z" keys:[[0 1]]}"#,
        "Unknown Object",
        "absent",
    );
    reject("Animation {tracks:[]}", "Empty", "[]");
    reject("Animation {tracks:[ball]}", "Expected Track", "ball");
    let first = r#"Track x {target:ball parameter:"position_x" keys:[[0 0]]}"#;
    reject(
        &format!("{first} Animation {{tracks:[x x]}}"),
        "Conflicting",
        "x",
    );
    reject(
        &format!(
            r#"{first} Animation {{tracks:[x y]}} Track y {{target:ball parameter:"position_x" keys:[[3 1]]}}"#
        ),
        "Conflicting",
        "y",
    );
}

#[test]
fn rejects_unrepresentable_rotation_subdivisions_before_export() {
    for (keys, reason) in [
        ("[[0 0][1 10000000]]", "4096"),
        ("[[1 0][1.0000001 360]]", "close"),
    ] {
        reject(
            &format!(
                r#"Animation {{tracks:[turn]}} Track turn {{target:ball parameter:"rotation_y" keys:{keys}}}"#
            ),
            reason,
            "[turn]",
        );
    }
}

#[test]
fn extreme_float_interpolation_remains_finite_and_integer_syntax_can_exceed_i64() {
    let doc=parse(r#"Sphere ball {radius:1}
        Animation {tracks:[x y]}
        Track x {target:ball parameter:"position_x" keys:[[0 -300000000000000000000000000000000000000][2 300000000000000000000000000000000000000]]}
        Track y {target:ball parameter:"position_y" keys:[[1 1]]}"#).unwrap();
    let scene = analyze(&doc).unwrap().into_scene();
    assert_eq!(
        scene.animations()[0].channels[0].keys[1].value,
        [0., 1., 0.]
    );
}
