use gltf::{
    Gltf,
    animation::{Interpolation, Property, util::ReadOutputs},
};
use puppet_core::analyze_scene;
use puppet_gltf::write_glb;
use puppet_parser::parse;

fn export(source: &str) -> Gltf {
    let doc = parse(source).unwrap();
    let scene = analyze_scene(&doc).unwrap().into_scene().into_meshes();
    let mut bytes = Vec::new();
    write_glb(&scene, &mut bytes).unwrap();
    Gltf::from_slice(&bytes).unwrap()
}

#[test]
fn parent_and_child_keep_distinct_local_translations_and_key_times() {
    let glb = export(
        r#"Spatial rig { position_y:2 Sphere ball { radius:1 position_z:7 } }
        Track move { target:rig parameter:"position_x" keys:[[0, 1], [2, 4]] }
        Track slide { target:rig parameter:"position_z" keys:[[0, 3], [2, 6]] }
        Track lift { target:ball parameter:"position_y" keys:[[0, -1], [1, 5]] }
        Animation { tracks:[lift, move, slide] }"#,
    );
    let clip = glb.animations().next().unwrap();
    assert_eq!(clip.channels().count(), 2, "one translation per node");
    for (name, end, expected) in [
        ("rig", 2., [[1., 2., 3.], [4., 2., 6.]]),
        ("ball", 1., [[0., -1., 7.], [0., 5., 7.]]),
    ] {
        let channel = clip
            .channels()
            .find(|c| c.target().node().name() == Some(name))
            .unwrap_or_else(|| panic!("missing target {name}"));
        let reader = channel.reader(|_| glb.blob.as_deref());
        let times: Vec<_> = reader.read_inputs().unwrap().collect();
        assert_eq!(times, [0., end], "{name} key times");
        let ReadOutputs::Translations(values) = reader.read_outputs().unwrap() else {
            panic!("expected translation for {name}")
        };
        assert_eq!(values.collect::<Vec<_>>(), expected, "{name} local XYZ");
    }
}

#[test]
fn scale_tracks_export_xyz_even_when_listed_in_zxy_order() {
    let glb = export(
        r#"Sphere ball { radius:1 }
        Track x { target:ball parameter:"scale_x" keys:[[0, 1], [1, 4]] }
        Track y { target:ball parameter:"scale_y" keys:[[0, 2], [1, 5]] }
        Track z { target:ball parameter:"scale_z" keys:[[0, 3], [1, 6]] }
        Animation { tracks:[z, x, y] }"#,
    );
    let clip = glb.animations().next().unwrap();
    assert_eq!(clip.channels().count(), 1, "axes share a scale channel");
    let channel = clip.channels().next().unwrap();
    let reader = channel.reader(|_| glb.blob.as_deref());
    let ReadOutputs::Scales(scales) = reader.read_outputs().unwrap() else {
        panic!("expected scale keys")
    };
    assert_eq!(
        scales.collect::<Vec<_>>(),
        [[1., 2., 3.], [4., 5., 6.]],
        "XYZ scales"
    );
}

#[test]
fn jump_has_three_local_channels_and_a_complete_positive_turn() {
    let glb = export(include_str!("../../../examples/jump.puppet"));
    let jump = glb.animations().next().unwrap();
    assert_eq!(jump.name(), Some("jump"), "clip name");
    assert_eq!(jump.channels().count(), 3, "one channel per transform");
    let paths: Vec<_> = jump.channels().map(|c| c.target().property()).collect();
    assert_eq!(
        paths,
        [Property::Translation, Property::Scale, Property::Rotation],
        "jump paths"
    );
    for channel in jump.channels() {
        let node = channel.target().node();
        assert_eq!(node.name(), Some("character"), "group target");
        assert_eq!(node.children().len(), 3, "all body parts follow the pivot");
        let sampler = channel.sampler();
        assert_eq!(
            sampler.interpolation(),
            Interpolation::Linear,
            "linear playback"
        );
        let reader = channel.reader(|_| glb.blob.as_deref());
        let times: Vec<_> = reader.read_inputs().unwrap().collect();
        assert!(times.windows(2).all(|w| w[0] < w[1]), "ordered times");
        assert_eq!(
            sampler.input().min(),
            Some([times[0]].into()),
            "start bound"
        );
        assert_eq!(
            sampler.input().max(),
            Some([*times.last().unwrap()].into()),
            "end bound"
        );
        assert_eq!(sampler.output().count(), times.len(), "one output per key");
        match reader.read_outputs().unwrap() {
            ReadOutputs::Translations(values) => {
                check_jump_height(&times, &values.collect::<Vec<_>>());
            }
            ReadOutputs::Scales(mut values) => {
                assert_eq!(values.nth(1), Some([1., 0.7, 1.]), "squash")
            }
            ReadOutputs::Rotations(values) => {
                let samples: Vec<_> = values.into_f32().collect();
                assert!(
                    samples.len() > 2,
                    "a full turn needs intermediate orientations"
                );
                for (t, q) in times.iter().zip(samples) {
                    let angle = (t - 0.2) / 0.6 * std::f32::consts::PI;
                    assert_rotation_at(*t, q, [0., angle.sin(), 0., angle.cos()]);
                }
            }
            _ => panic!("unexpected weights"),
        }
    }
}

fn check_jump_height(times: &[f32], positions: &[[f32; 3]]) {
    let apex = times.iter().position(|&t| t == 0.5).expect("apex time");
    assert_eq!(positions[apex], [0., 2., 0.], "apex height");
    for time in [0.275, 0.353, 0.65, 0.725] {
        let height = position_at(times, positions, time)[1];
        let expected = 2. - 1.4 * ((time - 0.5) / 0.3).powi(2);
        assert!(
            (height - expected).abs() < 0.001,
            "height {height} at {time}s"
        );
    }
}

// Reconstruct LINEAR playback between exported keys, independent of sample count.
fn position_at(times: &[f32], positions: &[[f32; 3]], time: f32) -> [f32; 3] {
    assert_eq!(times.len(), positions.len(), "one position per key");
    let i = times.partition_point(|&t| t < time);
    assert!(
        (1..times.len()).contains(&i),
        "no interval covering {time}s"
    );
    let fraction = (time - times[i - 1]) / (times[i] - times[i - 1]);
    std::array::from_fn(|axis| {
        positions[i - 1][axis] * (1. - fraction) + positions[i][axis] * fraction
    })
}

#[test]
fn each_outgoing_curve_applies_only_until_the_next_key() {
    // Allow 5 mm over the 8 m span, including between the sampled keys.
    const MAX_ERROR_METERS: f32 = 0.005;
    let glb = export(
        r#"Sphere ball { radius:1 }
        Track slide { target:ball parameter:"position_z" keys:[
            [0, 0, "ease_in"], [4, 8, "ease_out"], [8, 0, "ease_in_out"],
            [12, 8, "linear"], [16, 0], [20, 8]
        ] }
        // These keys force the exporter to sample inside both linear Z spans.
        Track lift { target:ball parameter:"position_y" keys:[[13, 1], [17, 3]] }
        Animation { tracks:[slide, lift] }"#,
    );
    let clip = glb.animations().next().unwrap();
    assert_eq!(clip.channels().count(), 1, "Y and Z share the time grid");
    let channel = clip.channels().next().unwrap();
    assert_eq!(
        channel.sampler().interpolation(),
        Interpolation::Linear,
        "GLB playback"
    );
    let reader = channel.reader(|_| glb.blob.as_deref());
    let times: Vec<_> = reader.read_inputs().unwrap().collect();
    let ReadOutputs::Translations(values) = reader.read_outputs().unwrap() else {
        panic!("expected slide translations")
    };
    let positions: Vec<_> = values.collect();
    // Quarter and three-quarter progress distinguish both halves of ease_in_out.
    for (time, expected) in [
        (1., 0.5),
        (5., 4.5),
        (9., 1.),
        (9.0625, 1.0625_f32.powi(2)),
        (11., 7.),
        (13., 6.),
        (17., 2.),
    ] {
        let z = position_at(&times, &positions, time)[2];
        assert!(
            (z - expected).abs() < MAX_ERROR_METERS,
            "Z at {time}s: {z}, expected {expected}"
        );
    }
}

#[test]
fn eased_negative_turn_keeps_its_direction_and_quadratic_timing() {
    let glb = export(
        r#"Sphere ball {radius:1}
        Animation {tracks:[turn]}
        Track turn {target:ball parameter:"rotation_y" keys:[[0, 0, "ease_in"], [1, -360]]}"#,
    );
    let animation = glb.animations().next().unwrap();
    let channel = animation.channels().next().unwrap();
    let reader = channel.reader(|_| glb.blob.as_deref());
    let ReadOutputs::Rotations(rotations) = reader.read_outputs().unwrap() else {
        panic!("expected rotations")
    };
    let times: Vec<_> = reader.read_inputs().unwrap().collect();
    assert!(times.len() > 2, "a full turn requires intermediate angles");
    for (time, q) in times.into_iter().zip(rotations.into_f32()) {
        let angle = -std::f32::consts::PI * time * time;
        assert_rotation_at(time, q, [0., angle.sin(), 0., angle.cos()]);
    }
}

fn assert_rotation_at(time: f32, actual: [f32; 4], expected: [f32; 4]) {
    assert!(
        actual
            .iter()
            .zip(expected)
            .all(|(a, b)| (a - b).abs() < 1e-5),
        "rotation at {time}s: {actual:?}, expected {expected:?}"
    );
}

#[test]
fn compound_rotation_preserves_yxz_order_and_static_channels_stay_absent() {
    let glb = export(
        r#"Sphere ball { radius:1 }
        Track x { target:ball parameter:"rotation_x" keys:[[0, 0], [1, 90]] }
        Track y { target:ball parameter:"rotation_y" keys:[[0, 0], [1, 90]] }
        Animation xy { tracks:[x, y] }
        Animation y_only { tracks:[y] }"#,
    );
    let mut animations = glb.animations();
    for (name, end) in [
        ("xy", [0.5, 0.5, -0.5, 0.5]),
        (
            "y_only",
            [
                0.,
                std::f32::consts::FRAC_1_SQRT_2,
                0.,
                std::f32::consts::FRAC_1_SQRT_2,
            ],
        ),
    ] {
        let animation = animations.next().unwrap();
        assert_eq!(animation.name(), Some(name), "clip order");
        assert_eq!(animation.channels().count(), 1, "merged axes");
        let channel = animation.channels().next().unwrap();
        assert_eq!(
            channel.target().property(),
            Property::Rotation,
            "animated property"
        );
        assert!(channel.target().node().mesh().is_some(), "shape target");
        let reader = channel.reader(|_| glb.blob.as_deref());
        let ReadOutputs::Rotations(keys) = reader.read_outputs().unwrap() else {
            panic!("expected rotations")
        };
        let samples: Vec<_> = keys.into_f32().collect();
        if name == "xy" {
            let times: Vec<_> = reader.read_inputs().unwrap().collect();
            check_compound_turn(&times, &samples);
        }
        assert_rotation_at(1., *samples.last().unwrap(), end);
    }
}

// Both axes advance from 0 to 90 degrees in one second. The product q_y * q_x
// has a negative Z component even though there is no Z track.
fn compound_orientation(time: f32) -> [f32; 4] {
    let (s, c) = (time * std::f32::consts::FRAC_PI_4).sin_cos();
    [s * c, s * c, -s * s, c * c]
}

fn check_compound_turn(times: &[f32], samples: &[[f32; 4]]) {
    // Bound playback error on this quarter turn without prescribing a key count.
    const MAX_ARC_ERROR_DEGREES: f32 = 0.02;
    assert_eq!(times.len(), samples.len(), "one rotation per key");
    assert_eq!(times.first(), Some(&0.), "start of compound turn");
    assert_eq!(times.last(), Some(&1.), "end of compound turn");
    for (&time, &q) in times.iter().zip(samples) {
        assert_rotation_at(time, q, compound_orientation(time));
    }
    for ([start, end], [a, b]) in times.array_windows().zip(samples.array_windows()) {
        assert!(
            start < end,
            "unordered rotation keys at {start}s and {end}s"
        );
        let time = (start + end) * 0.5;
        let error_degrees = midpoint_error_degrees(a, b, compound_orientation(time));
        assert!(
            error_degrees < MAX_ARC_ERROR_DEGREES,
            "midpoint error at {time}s: {error_degrees} degrees"
        );
    }
}

fn midpoint_error_degrees(a: &[f32; 4], b: &[f32; 4], expected: [f32; 4]) -> f32 {
    // For continuous unit quaternions the normalized sum is the arc midpoint.
    let sum: [f32; 4] = std::array::from_fn(|i| a[i] + b[i]);
    let length = sum.iter().map(|v| v * v).sum::<f32>().sqrt();
    let chord = sum
        .iter()
        .zip(expected)
        .map(|(v, target)| (v / length - target).powi(2))
        .sum::<f32>()
        .sqrt();
    // The rotation angle is twice the angle between the quaternions.
    4. * (chord * 0.5).asin().to_degrees()
}

#[test]
fn only_named_references_in_tracks_create_glb_channels() {
    let glb = export(
        r#"Sphere ball {radius:1}
        Track idle {target:ball parameter:"scale_x" keys:[[0, 1]]}"#,
    );
    assert_eq!(glb.animations().len(), 0, "unreferenced track");
}

#[test]
fn large_initial_angle_preserves_the_direction_of_each_arc() {
    let glb = export(
        r#"Sphere ball {radius:1}
        Animation turn {tracks:[x]}
        Track x {target:ball parameter:"rotation_x" keys:[[0, 2147483648], [1, 2147483904]]}"#,
    );
    let animation = glb.animations().next().unwrap();
    let channel = animation.channels().next().unwrap();
    let ReadOutputs::Rotations(keys) = channel
        .reader(|_| glb.blob.as_deref())
        .read_outputs()
        .unwrap()
    else {
        panic!("expected rotations")
    };
    let samples: Vec<_> = keys.into_f32().collect();
    let mut total = 0.;
    for pair in samples.windows(2) {
        let [x, _, _, w] = pair[0];
        let [next_x, _, _, next_w] = pair[1];
        let delta = 2.
            * (w * next_x - x * next_w)
                .atan2(x * next_x + w * next_w)
                .to_degrees();
        assert!(delta > 0. && delta < 180., "unexpected step {delta}");
        total += delta;
    }
    assert!((total - 256.).abs() < 0.001, "total turn {total}");
}

#[test]
fn full_turn_at_coarse_timestamps_keeps_constant_speed_in_glb() {
    let glb = export(
        r#"Sphere ball {radius:1}
        Animation {tracks:[turn]}
        Track turn {target:ball parameter:"rotation_y" keys:[[16777216, 0], [16777224, 360]]}"#,
    );
    let animation = glb.animations().next().unwrap();
    let channel = animation.channels().next().unwrap();
    let reader = channel.reader(|_| glb.blob.as_deref());
    let ReadOutputs::Rotations(rotations) = reader.read_outputs().unwrap() else {
        panic!("expected rotations")
    };
    let times: Vec<_> = reader.read_inputs().unwrap().collect();
    assert_eq!(times.len(), 5, "each quarter turn must be represented");
    assert_eq!(
        channel.sampler().output().count(),
        times.len(),
        "rotation per timestamp"
    );
    for (time, q) in times.into_iter().zip(rotations.into_f32()) {
        let half_angle = (time - 16777216.) * std::f32::consts::PI / 8.;
        assert_rotation_at(time, q, [0., half_angle.sin(), 0., half_angle.cos()]);
    }
}
