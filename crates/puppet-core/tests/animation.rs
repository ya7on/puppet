use puppet_core::{TransformProperty, analyze_scene};
use puppet_parser::{Diagnostic, DiagnosticCode, parse};

#[test]
fn coincident_axis_times_emit_one_key_and_preserve_negative_zero() {
    let doc = parse(
        r#"Sphere ball {radius:1}
        Track x {target:ball parameter:"position_x" keys:[[0,1],[2,3]]}
        Track y {target:ball parameter:"position_y" keys:[[1,4],[2,5]]}
        Track z {target:ball parameter:"position_z" keys:[[-0.0,6]]}
        Animation {tracks:[y,x,z]}"#,
    )
    .unwrap();
    let scene = analyze_scene(&doc).unwrap().into_scene();
    let keys = &scene.animations()[0].channels[0].keys;
    let times: Vec<_> = keys.iter().map(|key| key.time.to_bits()).collect();
    assert_eq!(
        times,
        [-0.0_f32, 1.0, 2.0].map(f32::to_bits),
        "merged times"
    );
    assert_eq!(
        keys[1].value.to_array(),
        [2., 4., 6.],
        "interpolation and hold"
    );
}

#[test]
fn forward_tracks_merge_independent_times_and_keep_local_defaults() {
    let doc = parse(
        r#"
        Animation jump {
            tracks:[horizontal, vertical]
            Track ignored {target:ball parameter:"scale_y" keys:[[0, 5]]}
        }
        Track horizontal { keys:[[1, 2], [3, 6]] target:ball parameter:"position_x" }
        Object group {
            Track vertical {target:ball parameter:"position_y" keys:[[0, 0], [2, 2], [4, 0]]}
            Spatial root { position_z:9 Sphere ball {radius:1 position_z:7} }
        }
        Animation rise { tracks:[vertical] }
    "#,
    )
    .unwrap();
    let scene = analyze_scene(&doc).unwrap().into_scene();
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
    let samples: Vec<_> = channel
        .keys
        .iter()
        .map(|k| (k.time, k.value.to_array()))
        .collect();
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
        rise.channels[0].keys[1].value.to_array(),
        [0., 2., 7.],
        "shared track uses the original base"
    );
}

#[test]
fn nested_tracks_neither_join_an_animation_nor_interrupt_spatial_parentage() {
    let doc = parse(
        r#"Spatial parent {
        Animation { tracks:[resize]
            Track {target:pivot parameter:"rotation_z" keys:[[0, 60]]
                Spatial pivot { Sphere {radius:1} }
            }
        }
    }
    Track resize { target:pivot parameter:"scale_z" keys:[[1, 2]] }"#,
    )
    .unwrap();
    let scene = analyze_scene(&doc).unwrap().into_scene().into_meshes();
    assert_eq!(scene.nodes()[0].children[0].index(), 1, "pivot parent");
    let animation = &scene.animations()[0];
    assert_eq!(animation.name, None, "anonymous animation");
    assert_eq!(animation.channels.len(), 1, "explicit membership only");
    assert_eq!(
        animation.channels[0].keys[0].value.to_array(),
        [1., 1., 2.],
        "single scale key"
    );
}

fn reject(fragment: &str, reason: &str, at: &str) -> Diagnostic {
    let source = format!("Sphere ball {{radius:1}} {fragment}");
    let errors = analyze_scene(&parse(&source).unwrap()).unwrap_err();
    let err = errors.into_iter().next().expect("invalid track");
    assert_eq!(err.code, DiagnosticCode::InvalidValue, "{fragment}");
    assert!(err.message.contains(reason), "{fragment} {err:?}");
    assert_eq!(&source[err.span.into_range()], at, "{fragment}");
    err
}

#[test]
fn invalid_times_values_and_container_shapes_mark_the_offending_literal() {
    for (keys, reason, at) in [
        ("[]", "Empty", "[]"),
        ("[1]", "array", "1"),
        ("[[0]]", "pair", "[0]"),
        ("[[0, 1, 2], [1, 2]]", "string", "2"),
        ("[[0, 1, 2, 3]]", "pair", "[0, 1, 2, 3]"),
        (
            r#"[[0, 1, "step"], [1, 2]]"#,
            "Unknown interpolation",
            r#""step""#,
        ),
        (
            r#"[[0, 1, "Linear"], [1, 2]]"#,
            "Unknown interpolation",
            r#""Linear""#,
        ),
        (r#"[[0, 1, "linear"]]"#, "last key", r#""linear""#),
        (r#"[[0, 1], [1, 2, "ease_in"]]"#, "last key", r#""ease_in""#),
        ("[[-1, 0]]", "Negative", "-1"),
        ("[[1, 2], [0, 3]]", "increase", "0"),
        ("[[1, 2], [1.00000001, 3]]", "increase", "1.00000001"),
        ("[[#FF0000, 0]]", "time", "#FF0000"),
        ("[[1, #FFFFFF]]", "position_y", "#FFFFFF"),
        ("[[1, [2, 3]]]", "position_y", "[2, 3]"),
        ("[[0, ball]]", "position_y", "ball"),
        (r#"[[0, "hi"]]"#, "position_y", r#""hi""#),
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
        r#"Track {target:ball parameter:"scale_x" keys:[[0, 0]]}"#,
        "positive",
        "0",
    );
    reject(
        r#"Track {target:ball parameter:"size" keys:[[0, 1]]}"#,
        "Unknown property",
        r#""size""#,
    );
    reject(
        r#"Track {target:ball parameter:"radius" keys:[[0, 1]]}"#,
        "Cannot animate",
        r#""radius""#,
    );
    reject(
        r#"Track {target:ball parameter:position_x keys:[[0, 1]]}"#,
        "string",
        "position_x",
    );
    reject(
        r#"Track {target:absent parameter:"rotation_z" keys:[[0, 1]]}"#,
        "Unknown Object",
        "absent",
    );
    reject("Animation {tracks:[]}", "Empty", "[]");
    reject("Animation {tracks:[ball]}", "Expected Track", "ball");
    let first = r#"Track x {target:ball parameter:"position_x" keys:[[0, 0]]}"#;
    reject(
        &format!("{first} Animation {{tracks:[x, x]}}"),
        "Conflicting",
        "x",
    );
    reject(
        &format!(
            r#"{first} Animation {{tracks:[x, y]}} Track y {{target:ball parameter:"position_x" keys:[[3, 1]]}}"#
        ),
        "Conflicting",
        "y",
    );
}

#[test]
fn rejects_unrepresentable_rotation_subdivisions_before_export() {
    for (keys, reason) in [
        ("[[0, 0], [1, 10000000]]", "4096"),
        ("[[1, 0], [1.0000001, 491521]]", "4096"),
        // 4097 two-second ticks. Two ticks would exceed the 120-degree limit.
        ("[[16777216, 0], [16785410, 491520]]", "4096"),
        (r#"[[0, 0, "ease_out"], [1, 500000]]"#, "4096"),
        ("[[1, 0], [1.0000001, 360]]", "close"),
        ("[[16777216, 0], [16777220, 241]]", "close"),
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
fn mixed_axes_keep_their_own_outgoing_curves_and_linear_defaults() {
    let doc = parse(
        r#"Sphere ball { radius:1 position_z:7 }
        Animation { tracks:[x, y] }
        Track x { target:ball parameter:"position_x" keys:[[0, 0, "ease_in"], [4, 16], [8, 0]] }
        Track y { target:ball parameter:"position_y" keys:[[1, 8, "ease_out"], [3, 0, "linear"], [7, 8]] }
    "#,
    )
    .unwrap();
    let scene = analyze_scene(&doc).unwrap().into_scene();
    let keys = &scene.animations()[0].channels[0].keys;
    for (time, expected) in [
        (0., [0., 8., 7.]),
        (1., [1., 8., 7.]),
        (2., [4., 2., 7.]),
        (3., [9., 0., 7.]),
        (4., [16., 2., 7.]),
        (7., [4., 8., 7.]),
        (8., [0., 8., 7.]),
    ] {
        let key = keys.iter().find(|k| k.time == time).unwrap();
        assert_eq!(key.value.to_array(), expected, "local position at {time}s");
    }
}

#[test]
fn eased_scale_slows_at_both_ends_and_preserves_constant_spans() {
    let doc = parse(
        r#"Sphere ball {radius:1}
        Animation {tracks:[size]}
        Track size {target:ball parameter:"scale_y"
            keys:[[0, 1, "ease_in_out"], [4, 9, "ease_in"], [5, 9]]}
    "#,
    )
    .unwrap();
    let scene = analyze_scene(&doc).unwrap().into_scene();
    let keys = &scene.animations()[0].channels[0].keys;
    let whole_seconds: Vec<_> = keys
        .iter()
        .filter(|k| k.time.fract() == 0.)
        .map(|k| k.value[1])
        .collect();
    assert_eq!(whole_seconds, [1., 2., 5., 8., 9., 9.], "scale by second");
    assert!(
        keys.iter().all(|k| (1.0..=9.).contains(&k.value[1])),
        "no overshoot"
    );
}

#[test]
fn changing_curve_requires_distinct_float_sample_times() {
    let err = reject(
        r#"Animation {tracks:[lift]}
        Track lift {target:ball parameter:"position_y" keys:[[1, 0, "ease_in"], [1.0000001, 1]]}"#,
        "too close",
        "[lift]",
    );
    assert_eq!(
        err.help.as_deref(),
        Some("Spread the key times farther apart."),
        "timing advice for a position track"
    );
}

#[test]
fn extreme_float_interpolation_remains_finite_and_integer_syntax_can_exceed_i64() {
    let doc=parse(r#"Sphere ball {radius:1}
        Animation {tracks:[x, y]}
        Track x {target:ball parameter:"position_x" keys:[[0, -300000000000000000000000000000000000000], [2, 300000000000000000000000000000000000000]]}
        Track y {target:ball parameter:"position_y" keys:[[1, 1]]}"#).unwrap();
    let scene = analyze_scene(&doc).unwrap().into_scene();
    assert_eq!(
        scene.animations()[0].channels[0].keys[1].value.to_array(),
        [0., 1., 0.]
    );
}

#[test]
fn merged_times_do_not_introduce_turns_on_a_constant_rotation_axis() {
    let doc = parse(
        r#"Sphere ball {radius:1}
        const angle = 100000000000000000000.0
        Animation {tracks:[x, y]}
        Track x {target:ball parameter:"rotation_x" keys:[[0, angle], [5, angle]]}
        Track y {target:ball parameter:"rotation_y" keys:[[1, 1]]}"#,
    )
    .unwrap();
    let scene = analyze_scene(&doc).unwrap().into_scene();
    let keys = &scene.animations()[0].channels[0].keys;
    assert_eq!(keys.len(), 3, "only the original timestamps");
    assert_eq!(keys[1].time, 1.);
    assert_eq!(keys[1].value.x, f64::from(1e20_f32));
}

#[test]
fn rounded_rotation_times_preserve_speed_and_bound_each_arc() {
    let doc = parse(
        r#"Sphere ball {radius:1}
        Animation {tracks:[turn]}
        Track turn {target:ball parameter:"rotation_y" keys:[[16777216, 0], [16777224, 360]]}"#,
    )
    .unwrap();
    let scene = analyze_scene(&doc).unwrap().into_scene();
    let keys = &scene.animations()[0].channels[0].keys;
    let angles: Vec<_> = keys
        .iter()
        .map(|k| (k.time - 16777216., k.value[1]))
        .collect();
    assert_eq!(
        angles,
        [(0., 0.), (2., 90.), (4., 180.), (6., 270.), (8., 360.)],
        "each two-second tick advances a quarter turn"
    );
}

#[test]
fn compound_turns_use_the_combined_limit_after_time_rounding() {
    let doc = parse(
        r#"Sphere ball {radius:1}
        Animation {tracks:[x, y]}
        Track x {target:ball parameter:"rotation_x" keys:[[16777216, 0], [16777224, 8]]}
        Track y {target:ball parameter:"rotation_y" keys:[[16777216, 0], [16777224, -4]]}"#,
    )
    .unwrap();
    let scene = analyze_scene(&doc).unwrap().into_scene();
    let keys = &scene.animations()[0].channels[0].keys;
    assert_eq!(keys.len(), 5, "four ticks for the compound turn");
    for [a, b] in keys.array_windows() {
        let elapsed = f64::from(b.time - 16777216.);
        assert_eq!(
            b.value.to_array(),
            [elapsed, -elapsed / 2., 0.],
            "orientation at {}s",
            b.time
        );
        assert!(b.time - a.time <= 2., "larger gaps exceed four degrees");
    }
}

#[test]
fn negative_zero_start_allows_the_full_rotation_step_budget() {
    let doc = parse(
        r#"Sphere ball {radius:1}
        Animation {tracks:[turn]}
        Track turn {target:ball parameter:"rotation_y" keys:[[-0, 0], [1, 491520]]}"#,
    )
    .unwrap();
    let scene = analyze_scene(&doc).unwrap().into_scene();
    let keys = &scene.animations()[0].channels[0].keys;
    assert_eq!(keys.len(), 4097, "4096 arcs and the initial key");
    assert_eq!(keys.last().unwrap().value[1], 491520., "exact endpoint");
}

#[test]
fn checking_shared_eased_tracks_reports_the_same_warnings_as_analysis() {
    let doc = parse(
        r#"Material spare {}
        Sphere ball {radius:1}
        Track t {target:ball parameter:"rotation_y" keys:[[0, 0, "ease_in"], [1, 720]]}
        Animation first {tracks:[t]} Animation second {tracks:[t]}
        Model {input:ball output:"pair.glb" animations:[first, second]}"#,
    )
    .unwrap();
    let warnings = puppet_core::check(&doc).unwrap();
    assert_eq!(warnings.len(), 1, "unused material");
    let analysis = analyze_scene(&doc).unwrap();
    assert_eq!(warnings, analysis.warnings(), "identical lint diagnostics");
    assert_eq!(
        analysis.into_scene().animations().len(),
        2,
        "both clips retained for baking"
    );
}

#[test]
fn each_rotation_interval_gets_a_fresh_budget_in_both_paths() {
    let doc = parse(
        r#"Sphere ball {radius:1}
        Animation spin {tracks:[turn]}
        Model {input:ball output:"turn.glb" animations:[spin]}
        Track turn {target:ball parameter:"rotation_x" keys:[[0, 0], [1, 491520], [2, 0]]}"#,
    )
    .unwrap();
    assert!(
        puppet_core::check(&doc).unwrap().is_empty(),
        "valid consecutive turns"
    );
    let scene = analyze_scene(&doc).unwrap().into_scene();
    let keys = &scene.animations()[0].channels[0].keys;
    assert_eq!(keys.len(), 8193, "two full budgets share one endpoint");
    assert_eq!(
        keys.last().unwrap().value[0],
        0.,
        "returns to the starting angle"
    );
}

#[test]
fn interleaved_axes_keep_channels_in_order_of_first_reference() {
    let doc = parse(
        r#"
        Sphere a {radius:1}
        Sphere b {radius:1 position_z:5}
        Track ax {target:a parameter:"position_x" keys:[[0,1]]}
        Track bx {target:b parameter:"position_x" keys:[[0,2]]}
        Track by {target:b parameter:"position_y" keys:[[0,3]]}
        Track size {target:b parameter:"scale_y" keys:[[0,4]]}
        Animation {tracks:[by, ax, size, bx]}
    "#,
    )
    .unwrap();
    let scene = analyze_scene(&doc).unwrap().into_scene();
    let channels = &scene.animations()[0].channels;
    let order: Vec<_> = channels
        .iter()
        .map(|c| (c.target.index(), c.property))
        .collect();
    assert_eq!(
        order,
        [
            (1, TransformProperty::Position),
            (0, TransformProperty::Position),
            (1, TransformProperty::Scale)
        ],
        "first reference defines channel order"
    );
    assert_eq!(
        channels[0].keys[0].value.to_array(),
        [2., 3., 5.],
        "both axes share the original channel and preserve z"
    );
}
