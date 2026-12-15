use gltf::Gltf;
use std::{
    fs,
    path::Path,
    process::{Command, Output},
};
use tempfile::tempdir;

fn run(dir: &Path, command: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_puppet"))
        .current_dir(dir)
        .args([command, "assets/rig.puppet"])
        .output()
        .unwrap()
}

#[test]
fn models_share_source_data_but_have_independent_roots_materials_and_ordered_clips() {
    let tmp = tempdir().unwrap();
    let dir = tmp.path();
    let assets = dir.join("assets");
    fs::create_dir(&assets).unwrap();
    fs::write(
        assets.join("rig.puppet"),
        r#"
        Model { input:rig output:"out/full.glb" animations:[turn, rise] }
        Model { input:ball output:"ball.glb" }
        Spatial rig { position_x:5
            Sphere ball {radius:1 material:paint position_x:2}
            Plane {width:1 depth:1}
        }
        Material paint {albedo_color:#ff0000}
        Animation rise {tracks:[lift]}
        Animation turn {tracks:[spin]}
        Track lift {target:ball parameter:"position_y" keys:[[0, 1], [1, 2]]}
        Track spin {target:rig parameter:"rotation_y" keys:[[0, 1], [1, 90]]}
    "#,
    )
    .unwrap();
    let check = run(dir, "check");
    assert_eq!(check.stdout, b"OK\n", "{check:?}");
    assert!(!assets.join("out").exists(), "check creates no directories");
    let bake = run(dir, "bake");
    assert_eq!(
        bake.stdout, b"assets/out/full.glb\nassets/ball.glb\n",
        "{bake:?}"
    );
    let full = Gltf::open(assets.join("out/full.glb")).unwrap();
    assert_eq!(
        full.animations()
            .map(|a| a.name().unwrap())
            .collect::<Vec<_>>(),
        ["turn", "rise"],
        "explicit order"
    );
    assert_eq!(
        full.animations()
            .nth(1)
            .unwrap()
            .channels()
            .next()
            .unwrap()
            .target()
            .node()
            .name(),
        Some("ball"),
        "target"
    );
    assert_eq!(full.materials().count(), 2, "shared and default");
    let ball = Gltf::open(assets.join("ball.glb")).unwrap();
    assert_eq!(ball.nodes().len(), 1, "selected shape only");
    assert_eq!(
        ball.nodes().next().unwrap().transform().decomposed().0,
        [2., 0., 0.],
        "local position"
    );
    assert_eq!(ball.materials().count(), 1, "unused default omitted");
    assert_eq!(ball.animations().count(), 0, "no implicit animation");
}

#[test]
fn both_commands_reject_output_aliases_and_preserve_existing_files() {
    for path in [
        "new/../one.glb",
        "new/../rig.puppet",
        "one.glb",
        "new/../folder",
    ] {
        let tmp = tempdir().unwrap();
        let dir = tmp.path();
        let assets = dir.join("assets");
        fs::create_dir_all(assets.join("folder")).unwrap();
        let source = format!(
            r#"Sphere part {{radius:1}}
            Model {{input:part output:"one.glb"}}
            Model {{input:part output:"{path}"}}"#
        );
        fs::write(assets.join("rig.puppet"), &source).unwrap();
        fs::write(assets.join("one.glb"), "previous").unwrap();
        for command in ["check", "bake"] {
            let result = run(dir, command);
            assert_eq!(
                result.status.code(),
                Some(1),
                "{command} {path}: {result:?}"
            );
            assert!(result.stdout.is_empty(), "{command} {path}");
            assert_eq!(
                fs::read(assets.join("one.glb")).unwrap(),
                b"previous",
                "{path}"
            );
            assert_eq!(
                fs::read_to_string(assets.join("rig.puppet")).unwrap(),
                source,
                "source"
            );
            if command == "check" {
                assert!(!assets.join("new").exists(), "read-only validation");
            }
        }
    }
}

#[test]
fn output_options_are_usage_errors() {
    for flag in ["-o", "--output"] {
        let result = Command::new(env!("CARGO_BIN_EXE_puppet"))
            .args(["bake", "input.puppet", flag, "out.glb"])
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(2), "{flag}");
    }
}
