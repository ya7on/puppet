use std::{fs, path::Path, process::Command};

use tempfile::tempdir;

fn check(directory: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_puppet"));
    command
        .current_dir(directory)
        .arg("check")
        .env_remove("PUPPET_INPUT")
        .env_remove("PUPPET_OUTPUT");
    command
}

#[test]
fn checks_one_source_without_creating_output() {
    let tmp = tempdir().unwrap();
    let dir = tmp.path();
    fs::write(
        dir.join("model.puppet"),
        include_str!("../../../examples/red_cube.puppet"),
    )
    .unwrap();

    let output = check(dir)
        .arg("model.puppet")
        .env("PUPPET_INPUT", "missing.puppet")
        .env("PUPPET_OUTPUT", "new/model.glb")
        .output()
        .unwrap();

    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"OK\n");
    assert!(output.stderr.is_empty());
    assert!(!dir.join("model.glb").exists());
    assert!(!dir.join("new").exists());
}

#[test]
fn uses_input_from_environment_and_preserves_existing_model() {
    let tmp = tempdir().unwrap();
    let dir = tmp.path();
    fs::write(
        dir.join("box.puppet"),
        include_str!("../../../examples/box.puppet"),
    )
    .unwrap();
    fs::write(dir.join("box.glb"), b"previous").unwrap();

    let output = check(dir)
        .env("PUPPET_INPUT", "box.puppet")
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"OK\n");
    assert_eq!(fs::read(dir.join("box.glb")).unwrap(), b"previous");
}

#[test]
fn reports_the_same_input_errors_as_bake() {
    let tmp = tempdir().unwrap();
    let dir = tmp.path();
    for (source, code) in [
        (None, "P006"),
        (Some("Box {"), "P001"),
        (Some("Box {}"), "P004"),
        (
            Some("Cylinder { radius_top: 0 radius_bottom: 0 height: 1 }"),
            "P005",
        ),
    ] {
        if let Some(source) = source {
            fs::write(dir.join("input.puppet"), source).unwrap();
        }
        let output = check(dir).arg("input.puppet").output().unwrap();
        let bake = Command::new(env!("CARGO_BIN_EXE_puppet"))
            .current_dir(dir)
            .args(["bake", "input.puppet"])
            .env_remove("PUPPET_OUTPUT")
            .output()
            .unwrap();

        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8_lossy(&output.stderr).contains(&format!("error[{code}]")));
        assert_eq!(output.stderr, bake.stderr);
        assert!(!dir.join("input.glb").exists());
    }
}

#[test]
fn requires_one_input_and_rejects_bake_options() {
    let tmp = tempdir().unwrap();
    for args in [
        &[][..],
        &["a.puppet", "b.puppet"],
        &["a.puppet", "-o", "a.glb"],
        &["a.puppet", "--open"],
    ] {
        let output = check(tmp.path()).args(args).output().unwrap();
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8_lossy(&output.stderr).contains("Usage:"));
    }
}
