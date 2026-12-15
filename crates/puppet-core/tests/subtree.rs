use glam::vec3;
use puppet_core::{SubtreeError, analyze_scene};
use puppet_parser::parse;

const RIG: &str = r#"
    Material red { albedo_color:#ff0000 }
    Material blue { albedo_color:#0000ff }
    Spatial parent {
        position_x:10 rotation_z:90 scale_y:3
        Sphere sibling { radius:1 material:blue }
        Spatial head {
            position_y:2
            Object {
                Sphere eye { radius:0.2 material:red position_z:1 }
                Sphere nose { radius:0.1 material:red }
            }
        }
        Spatial tail {}
    }
    Track lift { target:head parameter:"position_x" keys:[[0, 1], [1, 2]] }
    Track blink { target:eye parameter:"scale_y" keys:[[0, 1], [1, 0.5]] }
    Track turn { target:tail parameter:"rotation_y" keys:[[0, 0], [1, 15]] }
    Track move { target:parent parameter:"position_y" keys:[[0, 0], [1, 3]] }
    Animation rise { tracks:[lift] }
    Animation close { tracks:[blink] }
    Animation mixed { tracks:[blink, turn] }
    Animation jump { tracks:[move] }
"#;

#[test]
fn selected_subtrees_rebase_links_and_materials_without_applying_ancestor_transforms() {
    let doc = parse(RIG).unwrap();
    let analysis = analyze_scene(&doc).unwrap();
    let head = analysis.subtree("head", &[]).unwrap();
    let [root, eye, nose] = head.nodes() else {
        panic!("expected head and its two shapes")
    };
    assert_eq!(head.roots()[0].index(), 0, "independent root");
    assert_eq!(
        root.transform.position,
        vec3(0., 2., 0.),
        "local translation"
    );
    assert_eq!(
        root.transform.rotation,
        vec3(0., 0., 0.),
        "parent rotation excluded"
    );
    assert_eq!(
        root.transform.scale,
        vec3(1., 1., 1.),
        "parent scale excluded"
    );
    assert_eq!(
        root.children
            .iter()
            .map(|id| id.index())
            .collect::<Vec<_>>(),
        [1, 2],
        "logical group is transparent"
    );
    assert_eq!(head.materials().len(), 1, "sibling material excluded");
    assert_eq!(
        head.materials()[0].name.as_deref(),
        Some("red"),
        "external declaration"
    );
    assert_eq!(eye.material(), nose.material(), "shared material");
    assert!(head.animations().is_empty(), "no implicit clips");

    let eye_only = analysis.subtree("eye", &["close"]).unwrap().into_meshes();
    assert_eq!(eye_only.nodes().len(), 1, "a shape can be a root");
    assert_eq!(
        eye_only.animations()[0].channels[0].target,
        eye_only.roots()[0],
        "shape target remapped"
    );
    assert_eq!(
        analysis.into_scene().animations().len(),
        4,
        "original clips remain available"
    );
}

#[test]
fn clip_order_local_target_ids_and_unanimated_axes_follow_the_selection() {
    let doc = parse(RIG).unwrap();
    let scene = analyze_scene(&doc)
        .unwrap()
        .subtree("head", &["close", "rise"])
        .unwrap();
    let [close, rise] = scene.animations() else {
        panic!("only selected clips")
    };
    assert_eq!(close.name.as_deref(), Some("close"), "selection order");
    assert_eq!(close.channels[0].target.index(), 1, "eye target");
    assert_eq!(rise.channels[0].target.index(), 0, "root target");
    assert_eq!(
        rise.channels[0].keys[1].value,
        puppet_core::DVec3::new(2., 2., 0.),
        "preserved local Y"
    );
}

#[test]
fn selections_reject_ancestors_and_siblings_even_when_other_tracks_are_valid() {
    let doc = parse(RIG).unwrap();
    let analysis = analyze_scene(&doc).unwrap();
    for (animation, target) in [("mixed", "tail"), ("jump", "parent")] {
        let error = analysis.subtree("head", &[animation]).unwrap_err();
        assert_eq!(
            error,
            SubtreeError::OutsideSubtree {
                animation: animation.into(),
                target: target.into()
            },
            "{animation}"
        );
        assert_eq!(
            error.to_string(),
            format!("Animation '{animation}' targets '{target}' outside the selected subtree")
        );
    }
}

#[test]
fn invalid_names_and_repeated_clips_fail_before_scene_construction() {
    let doc = parse(RIG).unwrap();
    let analysis = analyze_scene(&doc).unwrap();
    for (root, clips, expected, message) in [
        (
            "absent",
            &[][..],
            SubtreeError::UnknownSpatial("absent".into()),
            "Unknown spatial node 'absent'",
        ),
        (
            "red",
            &[],
            SubtreeError::UnknownSpatial("red".into()),
            "Unknown spatial node 'red'",
        ),
        (
            "head",
            &["eye"],
            SubtreeError::UnknownAnimation("eye".into()),
            "Unknown animation 'eye'",
        ),
        (
            "head",
            &["rise", "rise"],
            SubtreeError::DuplicateAnimation("rise".into()),
            "Duplicate animation 'rise'",
        ),
    ] {
        let error = analysis.subtree(root, clips).unwrap_err();
        assert_eq!(error, expected, "{root} with {clips:?}");
        assert_eq!(error.to_string(), message);
    }
}
