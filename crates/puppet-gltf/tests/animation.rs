use gltf::{
    Gltf,
    animation::{Interpolation, Property, util::ReadOutputs},
};
use puppet_core::analyze;
use puppet_gltf::write_glb;
use puppet_parser::parse;

fn export(source: &str) -> Gltf {
    let doc = parse(source).unwrap();
    let scene = analyze(&doc).unwrap().into_scene().into_meshes();
    let mut bytes = Vec::new();
    write_glb(&scene, &mut bytes).unwrap();
    Gltf::from_slice(&bytes).unwrap()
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
                let positions: Vec<_> = values.collect();
                let apex = times.iter().position(|&t| t == 0.5).expect("apex time");
                assert_eq!(positions[apex], [0., 2., 0.], "apex height");
                for time in [0.275, 0.353, 0.65, 0.725] {
                    let i = times.partition_point(|&t| t < time);
                    let fraction = (time - times[i - 1]) / (times[i] - times[i - 1]);
                    let height = positions[i - 1][1] * (1. - fraction) + positions[i][1] * fraction;
                    let expected = 2. - 1.4 * ((time - 0.5) / 0.3).powi(2);
                    assert!(
                        (height - expected).abs() < 0.001,
                        "height {height} at {time}s"
                    );
                }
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
                    approx(q, [0., angle.sin(), 0., angle.cos()]);
                }
            }
            _ => panic!("unexpected weights"),
        }
    }
}

#[test]
fn eased_negative_turn_keeps_its_direction_and_quadratic_timing() {
    let glb = export(
        r#"Sphere ball {radius:1}
        Animation {tracks:[turn]}
        Track turn {target:ball parameter:"rotation_y" keys:[[0 0 "ease_in"][1 -360]]}"#,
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
        approx(q, [0., angle.sin(), 0., angle.cos()]);
    }
}

fn approx(actual: [f32; 4], expected: [f32; 4]) {
    assert!(
        actual
            .iter()
            .zip(expected)
            .all(|(a, b)| (a - b).abs() < 1e-5),
        "{actual:?} vs {expected:?}"
    );
}

#[test]
fn compound_rotation_preserves_yxz_order_and_static_channels_stay_absent() {
    let glb = export(
        r#"Sphere ball { radius:1 }
        Track x { target:ball parameter:"rotation_x" keys:[[0 0][1 90]] }
        Track y { target:ball parameter:"rotation_y" keys:[[0 0][1 90]] }
        Animation xy { tracks:[x y] }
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
            assert!(samples.len() > 2, "compound motion is sampled");
        }
        approx(*samples.last().unwrap(), end);
    }
}

#[test]
fn only_named_references_in_tracks_create_glb_channels() {
    let glb = export(
        r#"Sphere ball {radius:1}
        Track idle {target:ball parameter:"scale_x" keys:[[0 1]]}"#,
    );
    assert_eq!(glb.animations().len(), 0, "unreferenced track");
}

#[test]
fn large_initial_angle_preserves_the_direction_of_each_arc() {
    let glb = export(
        r#"Sphere ball {radius:1}
        Animation turn {tracks:[x]}
        Track x {target:ball parameter:"rotation_x" keys:[[0 2147483648][1 2147483904]]}"#,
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
