use puppet_core::{analyze, check, check_with_textures};
use puppet_parser::{DiagnosticCode, parse};

#[test]
fn documents_require_declared_resources_even_when_geometry_exists() {
    for source in ["", "Material unused {}", "Sphere ball { radius:1 }"] {
        let doc = parse(source).unwrap();
        let errors = check(&doc).unwrap_err();
        assert_eq!(errors, analyze(&doc).unwrap_err(), "{source}");
        assert_eq!(
            errors[0].code,
            DiagnosticCode::MissingDeclaration,
            "{source}"
        );
        assert_eq!(errors[0].label, "no output declared", "{source}");
    }
}

#[test]
fn output_paths_and_model_references_are_validated_without_a_filesystem() {
    let cases = [
        ("Resource {}", "Missing required property 'output'"),
        (r#"Resource { output:" " }"#, "Invalid output"),
        (r#"Resource { output:"/invalid" }"#, "Invalid output"),
        #[cfg(windows)]
        (
            r#"Model {input:ball output:"C:model.glb"}"#,
            "Invalid output",
        ),
        #[cfg(windows)]
        (
            r#"Texture {input:grain output:"d:map.png"} Noise grain {}"#,
            "Invalid output",
        ),
        ("Model { input:ball }", "Missing required property 'output'"),
        (
            r#"Model {output:"a.glb"}"#,
            "Missing required property 'input'",
        ),
        (r#"Model {input:ball output:" "}"#, "Invalid output"),
        (
            r#"Model {input:ball output:"/tmp/a.glb"}"#,
            "Invalid output",
        ),
        (
            r#"Model {input:ball output:"a"} Model {input:ball output:"a"}"#,
            "Duplicate output",
        ),
        (r#"Model {input:paint output:"a"}"#, "Expected Spatial"),
        (r#"Model {input:empty output:"a"}"#, "no geometry"),
        (
            r#"Model {input:ball output:"a" animations:[ball]}"#,
            "Expected Animation",
        ),
        (
            r#"Model {input:ball output:"a" animations:[rise, rise]}"#,
            "Duplicate animation",
        ),
        (
            r#"Model {input:other output:"a" animations:[rise]}"#,
            "targets 'ball' outside",
        ),
    ];
    for (model, problem) in cases {
        let doc = parse(&format!(
            r#"{model}
            Material paint {{}}
            Spatial empty {{}}
            Sphere ball {{radius:1}}
            Sphere other {{radius:1}}
            Animation rise {{tracks:[lift]}}
            Track lift {{target:ball parameter:"position_y" keys:[[0, 1]]}}"#
        ))
        .unwrap();
        let errors = analyze(&doc).unwrap_err();
        assert_eq!(errors, check_with_textures(&doc).unwrap_err(), "{model}");
        assert_eq!(errors.len(), 1, "{model}: {errors:?}");
        assert!(errors[0].message.contains(problem), "{model}: {errors:?}");
        assert!(errors[0].help.is_some(), "actionable help for {model}");
    }
}

#[test]
fn output_declarations_do_not_reparent_spatial_children() {
    let doc = parse(
        r#"
        Spatial rig {
            Model { input:rig output:"a.glb" Sphere ball {radius:1} }
            Model { input:ball output:"b.glb" animations:[] }
        }"#,
    )
    .unwrap();
    let report = check_with_textures(&doc).unwrap();
    assert_eq!(report.outputs, ["a.glb", "b.glb"], "declaration order");
    let analysis = analyze(&doc).unwrap();
    let scenes: Vec<_> = analysis.models().map(|model| model.scene()).collect();
    assert_eq!(scenes[0].nodes().len(), 2, "child retained through Model");
    assert_eq!(
        scenes[0].nodes()[0].children[0].index(),
        1,
        "spatial parent"
    );
    assert_eq!(scenes[1].nodes().len(), 1, "shape exported independently");
}

#[test]
fn last_descendant_keeps_its_target_in_both_group_and_leaf_exports() {
    let doc = parse(
        r#"Model {input:rig animations:[move] output:"rig.glb"}
        Model {input:tip animations:[move] output:"tip.glb"}
        Animation move {tracks:[rise]}
        Track rise {target:tip parameter:"position_y" keys:[[0,2]]}
        Spatial rig {Object {Plane tip {width:1 depth:1}}}
        Spatial sibling {}"#,
    )
    .unwrap();
    let analysis = analyze(&doc).unwrap();
    let targets: Vec<_> = analysis
        .models()
        .map(|model| {
            let scene = model.scene();
            let target = scene.animations()[0].channels[0].target;
            assert_eq!(
                scene.nodes()[target.index()].name.as_deref(),
                Some("tip"),
                "selected leaf"
            );
            target.index()
        })
        .collect();
    assert_eq!(targets, [1, 0], "each export uses local node IDs");
}
