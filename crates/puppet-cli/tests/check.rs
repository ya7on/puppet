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
fn closed_stdout_pipe_keeps_a_successful_check_silent() {
    let tmp = tempdir().unwrap();
    fs::write(
        tmp.path().join("input.puppet"),
        include_str!("../../../examples/cube.puppet"),
    )
    .unwrap();
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);

    let output = check(tmp.path())
        .arg("input.puppet")
        .stdout(writer)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
}

#[cfg(unix)]
#[test]
fn both_commands_warn_on_other_stdout_errors_and_keep_success() {
    use std::os::{fd::OwnedFd, unix::net::UnixDatagram};

    let tmp = tempdir().unwrap();
    fs::write(
        tmp.path().join("input.puppet"),
        include_str!("../../../examples/cube.puppet"),
    )
    .unwrap();
    for (command, description) in [("check", "check result"), ("bake", "output path")] {
        // A datagram socket with no destination rejects writes without a broken pipe.
        let stdout = OwnedFd::from(UnixDatagram::unbound().unwrap());
        let output = Command::new(env!("CARGO_BIN_EXE_puppet"))
            .current_dir(tmp.path())
            .args([command, "input.puppet"])
            .env_remove("PUPPET_INPUT")
            .env_remove("PUPPET_OUTPUT")
            .stdout(stdout)
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{command}: {output:?}");
        assert!(
            stderr.starts_with(&format!("warning: Could not print the {description}: ")),
            "{command}: {stderr}"
        );
    }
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
            Some(
                r#"Sphere ball {radius:1} Animation {tracks:[t]}
            Track t {target:ball parameter:"rotation_y" keys:[[1, 0], [1.0000001, 360]]}"#,
            ),
            "P005",
        ),
        (
            Some(
                r#"Sphere ball {radius:1} Animation {tracks:[t]}
            Track t {target:ball parameter:"rotation_y" keys:[[0, 0], [1, 491521]]}"#,
            ),
            "P005",
        ),
        (Some("Material spare {}"), "P004"),
        (
            Some("Material spare {} Box {width:1 height:1 depth:1 material:missing}"),
            "P005",
        ),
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

        let case = format!("{code} for {source:?}");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(1), "{case}: {stderr}");
        assert!(output.stdout.is_empty(), "{case}: {output:?}");
        assert!(
            stderr.contains(&format!("error[{code}]")),
            "{case}: {stderr}"
        );
        assert!(!stderr.contains("warning["), "{case}: {stderr}");
        assert_eq!(output.stderr, bake.stderr, "{case}");
        assert!(!dir.join("input.glb").exists(), "{case}");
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
        assert!(output.stdout.is_empty(), "{args:?}: {output:?}");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("Usage:"),
            "{args:?}: {output:?}"
        );
    }
}

#[test]
fn unused_material_warns_on_both_commands_without_changing_success_output() {
    let tmp = tempdir().unwrap();
    let dir = tmp.path();
    fs::write(
        dir.join("model.puppet"),
        "Box part {width:1 height:1 depth:1}\nMaterial spare {}\nModel {input:part output:\"model.glb\"}",
    )
    .unwrap();

    let checked = check(dir).arg("model.puppet").output().unwrap();
    assert!(checked.status.success(), "{checked:?}");
    assert_eq!(checked.stdout, b"OK\n");
    assert!(!dir.join("model.glb").exists());
    let stderr = String::from_utf8_lossy(&checked.stderr);
    assert_eq!(stderr.matches("warning[W001]").count(), 1, "{stderr}");
    assert!(stderr.contains("model.puppet:2:10"), "{stderr}");
    assert!(stderr.contains("material: spare"), "{stderr}");
    assert!(
        stderr.contains("https://ya7on.github.io/puppet/errors.html#w001"),
        "{stderr}"
    );

    let baked = Command::new(env!("CARGO_BIN_EXE_puppet"))
        .current_dir(dir)
        .args(["bake", "model.puppet"])
        .env_remove("PUPPET_OUTPUT")
        .output()
        .unwrap();
    assert!(baked.status.success(), "{baked:?}");
    assert_eq!(baked.stdout, b"model.glb\n");
    assert_eq!(baked.stderr, checked.stderr);
    let glb = gltf::Gltf::open(dir.join("model.glb")).unwrap();
    assert_eq!(glb.materials().len(), 1, "only the implicit material");
    assert_eq!(
        glb.materials().next().unwrap().name(),
        None,
        "spare omitted"
    );
    assert_eq!(glb.meshes().count(), 1);
}
