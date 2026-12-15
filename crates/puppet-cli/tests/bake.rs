use std::{fs, path::Path, process::Command};

use gltf::Gltf;
use tempfile::tempdir;

const UNIT_BOX: &str = r#"Box part { width: 1 height: 1 depth: 1 }
Model { input:part output:"input.glb" }"#;

fn bake(directory: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_puppet"));
    command
        .current_dir(directory)
        .arg("bake")
        .env_remove("PUPPET_INPUT")
        .env_remove("PUPPET_OUTPUT");
    command
}

#[test]
fn bakes_example_beside_source_and_replaces_an_older_output() {
    let tmp = tempdir().unwrap();
    let dir = tmp.path();
    fs::write(
        dir.join("box.puppet"),
        include_str!("../../../examples/box.puppet"),
    )
    .unwrap();
    fs::write(dir.join("box.glb"), "old model").unwrap();
    let output = bake(dir).arg("box.puppet").output().unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(String::from_utf8(output.stdout).unwrap().trim(), "box.glb");

    let model = Gltf::open(dir.join("box.glb")).unwrap();
    let root = model.default_scene().unwrap().nodes().next().unwrap();
    assert_eq!(root.name(), Some("assembly"), "explicit model root");
    let nodes: Vec<_> = root.children().collect();
    assert_eq!(nodes.len(), 2);
    assert_eq!(nodes[0].name(), Some("base"));
    assert_eq!(nodes[1].name(), Some("tower"));
    assert_eq!(nodes[0].transform().decomposed().0, [0., 0.25, 0.]);
    assert_eq!(nodes[1].transform().decomposed().0, [0., 1.5, 0.]);
    let primitive = nodes[0].mesh().unwrap().primitives().next().unwrap();
    assert_eq!(primitive.bounding_box().max, [2., 0.25, 1.5]);
    let reader = primitive.reader(|_| model.blob.as_deref());
    assert_eq!(reader.read_positions().unwrap().len(), 24);
    assert_eq!(reader.read_normals().unwrap().len(), 24);
    assert_eq!(reader.read_indices().unwrap().into_u32().len(), 36);
}

#[test]
fn closed_stdout_pipe_keeps_the_model_and_success_status() {
    let tmp = tempdir().unwrap();
    let dir = tmp.path();
    fs::write(dir.join("input.puppet"), UNIT_BOX).unwrap();
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);

    let output = bake(dir)
        .arg("input.puppet")
        .stdout(writer)
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    Gltf::open(dir.join("input.glb")).unwrap();
}

#[test]
fn closed_stderr_pipe_preserves_the_bake_failure_status() {
    let tmp = tempdir().unwrap();
    let dir = tmp.path();
    fs::write(dir.join("invalid.puppet"), "Box {}").unwrap();
    fs::write(dir.join("old.glb"), "previous").unwrap();

    for input in ["missing.puppet", "invalid.puppet"] {
        let (reader, writer) = std::io::pipe().unwrap();
        drop(reader);
        let output = bake(dir).arg(input).stderr(writer).output().unwrap();
        assert_eq!(output.status.code(), Some(1), "{input}");
        assert!(output.stdout.is_empty());
        assert_eq!(fs::read(dir.join("old.glb")).unwrap(), b"previous");
    }
}

#[test]
fn uses_input_environment_and_declared_output_and_creates_directories() {
    let tmp = tempdir().unwrap();
    let dir = tmp.path();
    fs::write(
        dir.join("env.puppet"),
        UNIT_BOX.replace("input.glb", "out/env.glb"),
    )
    .unwrap();
    let output = bake(dir)
        .env("PUPPET_INPUT", "env.puppet")
        .env("PUPPET_OUTPUT", "env.glb")
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let model = Gltf::open(dir.join("out/env.glb")).unwrap();
    let node = model.nodes().next().unwrap();
    assert_eq!(node.name(), Some("part"));
    assert_eq!(node.transform().decomposed().0, [0.; 3]);
    assert!(!dir.join("env.glb").exists());
}

#[test]
fn explicit_input_overrides_environment_and_legacy_output_is_ignored() {
    let tmp = tempdir().unwrap();
    let dir = tmp.path();
    fs::write(
        dir.join("cli.puppet"),
        include_str!("../../../examples/cube.puppet"),
    )
    .unwrap();
    let destination = dir.join("cube.glb");
    let output = bake(dir)
        .arg("cli.puppet")
        .env("PUPPET_INPUT", "missing.puppet")
        .env("PUPPET_OUTPUT", "env.glb")
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert!(!dir.join("env.glb").exists());
    let model = Gltf::open(destination).unwrap();
    assert_eq!(model.nodes().next().unwrap().name(), Some("cube"));
}

#[cfg(target_os = "linux")]
#[test]
fn missing_launcher_warns_only_after_a_successful_bake() {
    let tmp = tempdir().unwrap();
    let dir = tmp.path();
    // Linux looks up desktop launchers on PATH. Keep the test independent of the desktop.
    let mut command = bake(dir);
    command.env("PATH", dir).args(["--open", "input.puppet"]);
    fs::write(
        dir.join("input.puppet"),
        UNIT_BOX.replace("input.glb", "my model.glb"),
    )
    .unwrap();
    let output = command.output().unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"my model.glb\n");
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("warning: Could not open 'my model.glb'")
    );

    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);
    let closed = command.stderr(writer).output().unwrap();
    assert_eq!(closed.status.code(), Some(0));
    Gltf::open(dir.join("my model.glb")).unwrap();

    fs::write(dir.join("input.puppet"), "Box {}").unwrap();
    let failed = command
        .stderr(std::process::Stdio::piped())
        .output()
        .unwrap();
    assert_eq!(failed.status.code(), Some(1));
    assert!(failed.stdout.is_empty());
    assert!(!String::from_utf8_lossy(&failed.stderr).contains("warning:"));
    Gltf::open(dir.join("my model.glb")).unwrap();
}

#[test]
fn rejects_missing_input() {
    let tmp = tempdir().unwrap();
    let output = bake(tmp.path()).output().unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("<INPUT>"));
}

#[test]
fn invalid_sources_never_replace_the_previous_model() {
    let tmp = tempdir().unwrap();
    let dir = tmp.path();
    fs::write(dir.join("old.glb"), "previous").unwrap();
    for (source, code, position) in [
        ("", "P004", "1:1"),
        ("// Paints\n  Material red {}", "P004", "2:3"),
        ("Box {}", "P004", "1:1"),
        ("box {width:1 height:2 depth:3}", "P003", "1:1"),
        ("Box {width:1 width:4 height:2 depth:3}", "P002", "1:14"),
        ("Box {width:1 height:2 depth:3\n Unknown {}}", "P003", "2:2"),
        ("Box {\n height: -2 width:1 depth:3}", "P005", "2:10"),
        ("Animation {tracks:[lift spin]}", "P001", "1:25"),
        ("Box {width:1height:2depth:3}", "P001", "1:12"),
        (
            "Box {width:1 height:2 depth:3 position_y:bad}",
            "P005",
            "1:42",
        ),
        (
            "Box {\nmaterial:other width:1 height:1 depth:1}\nBox other {width:1 height:1 depth:1}",
            "P005",
            "2:10",
        ),
        (
            "Box other {width:1 height:1 depth:1}\nBox {material:other width:1 height:1 depth:1}",
            "P005",
            "2:15",
        ),
        (
            "ExtrudedPolygon { height:1 points:[[0, 0],\n [1], [0, 1]] }",
            "P005",
            "2:2",
        ),
        ("// hello\n@", "P001", "2:1"),
    ] {
        fs::write(dir.join("bad.puppet"), source).unwrap();
        let output = bake(dir).arg("bad.puppet").output().unwrap();
        assert_eq!(output.status.code(), Some(1));
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains(&format!("error[{code}]:"))
                && stderr.contains(&format!("bad.puppet:{position}")),
            "{stderr}"
        );
        assert!(stderr.contains("Help"), "{stderr}");
        assert!(
            stderr.contains(&format!(
                "https://ya7on.github.io/puppet/errors.html#{}",
                code.to_ascii_lowercase()
            )),
            "{stderr}"
        );
        assert!(output.stdout.is_empty());
        assert_eq!(fs::read(dir.join("old.glb")).unwrap(), b"previous");
    }
}

#[test]
fn reports_every_missing_dimension_in_one_bake() {
    let tmp = tempdir().unwrap();
    fs::write(tmp.path().join("boxes.puppet"), "Box {}\nBox {}").unwrap();
    let output = bake(tmp.path()).arg("boxes.puppet").output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(stderr.matches("error[P004]:").count(), 6);
    assert_eq!(stderr.matches("errors.html#p004").count(), 6);
    assert!(stderr.contains("boxes.puppet:1:1"));
    assert!(stderr.contains("boxes.puppet:2:1"));
}

#[test]
fn refuses_to_overwrite_source_through_a_missing_directory() {
    let tmp = tempdir().unwrap();
    let dir = tmp.path();
    let input = dir.join("input.puppet");
    let model = UNIT_BOX.replace("input.glb", "new/../input.puppet");
    let source = model.as_bytes();
    fs::write(&input, source).unwrap();

    let output = bake(dir).arg("input.puppet").output().unwrap();

    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.starts_with("error[P006]: "), "{stderr}");
    assert!(stderr.contains("input: input.puppet"));
    assert!(stderr.contains("output: new/../input.puppet"));
    assert!(stderr.contains("help: ") && stderr.contains("output"));
    assert!(
        stderr
            .trim_end()
            .ends_with("https://ya7on.github.io/puppet/errors.html#p006")
    );
    assert_eq!(fs::read(input).unwrap(), source);
}

#[test]
fn reports_file_errors_and_refuses_to_overwrite_source() {
    let tmp = tempdir().unwrap();
    let dir = tmp.path();
    let source = UNIT_BOX;
    fs::write(dir.join("input.puppet"), source).unwrap();
    for (input, destination, context, help) in [
        (
            "missing.puppet",
            "out.glb",
            "path: missing.puppet",
            "read permissions",
        ),
        (
            "input.puppet",
            "./input.puppet",
            "output: ./input.puppet",
            "output",
        ),
        (
            "input.puppet",
            "input.puppet/out.glb",
            "path: input.puppet",
            "directory",
        ),
        ("input.puppet", ".", "path: .", "free space"),
    ] {
        let source = UNIT_BOX.replace("input.glb", destination);
        fs::write(dir.join("input.puppet"), &source).unwrap();
        let output = bake(dir).arg(input).output().unwrap();
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.starts_with("error[P006]: "), "{stderr}");
        assert!(
            stderr.contains("help: ") && stderr.contains(help),
            "{stderr}"
        );
        assert!(stderr.contains(context), "{stderr}");
        assert_eq!(stderr.contains("cause: "), destination != "./input.puppet");
        assert_eq!(
            fs::read_to_string(dir.join("input.puppet")).unwrap(),
            source
        );
        assert_eq!(fs::read_dir(dir).unwrap().count(), 1);
    }
}

#[cfg(unix)]
#[test]
fn reports_an_unresolvable_output_without_replacing_the_link() {
    let tmp = tempdir().unwrap();
    let dir = tmp.path();
    fs::write(
        dir.join("input.puppet"),
        UNIT_BOX.replace("input.glb", "loop.glb"),
    )
    .unwrap();
    let link = dir.join("loop.glb");
    std::os::unix::fs::symlink("loop.glb", &link).unwrap();
    let output = bake(dir).arg("input.puppet").output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.starts_with("error[P006]: "), "{stderr}");
    assert!(stderr.contains("path: loop.glb"));
    assert!(stderr.contains("cause: "));
    assert_eq!(fs::read_link(link).unwrap(), Path::new("loop.glb"));
}

#[test]
fn unreadable_encoding_suggests_utf8() {
    let tmp = tempdir().unwrap();
    fs::write(tmp.path().join("bad.puppet"), [0xff]).unwrap();
    let output = bake(tmp.path()).arg("bad.puppet").output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.starts_with("error[P006]: "));
    assert!(
        stderr
            .lines()
            .any(|line| line.contains("help: ") && line.contains("UTF-8"))
    );
}

#[test]
fn invalid_values_share_a_code_but_explain_each_problem() {
    let tmp = tempdir().unwrap();
    let source =
        "Box { position_x:left height:2 depth:3 width:9999999999999999999999999999999999999999 }";
    fs::write(tmp.path().join("bad.puppet"), source).unwrap();
    let output = bake(tmp.path()).arg("bad.puppet").output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(stderr.matches("error[P005]:").count(), 2);
    assert!(stderr.contains("Expected a number for 'position_x'"));
    assert!(stderr.contains("magnitude is too large"));
    assert!(stderr.contains("32-bit floating-point"));
    assert_eq!(stderr.matches("Help").count(), 2);
    assert_eq!(
        stderr
            .matches("https://ya7on.github.io/puppet/errors.html#p005")
            .count(),
        2
    );
}

#[test]
fn command_help_links_to_the_error_catalog() {
    for args in [&["--help"][..], &["bake", "--help"], &["check", "--help"]] {
        let output = Command::new(env!("CARGO_BIN_EXE_puppet"))
            .args(args)
            .output()
            .unwrap();
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        let help = String::from_utf8(output.stdout).unwrap();
        assert!(help.contains("https://ya7on.github.io/puppet/errors.html"));
    }
}

#[test]
fn diagnostic_links_target_unique_book_headings() {
    use puppet_parser::DiagnosticCode::{
        DuplicateDeclaration, ExportError, FileError, InvalidStructure, InvalidSyntax,
        InvalidValue, MissingDeclaration, UnusedMaterial,
    };

    let catalog = include_str!("../../../book/src/errors.md");
    for code in [
        InvalidSyntax,
        DuplicateDeclaration,
        InvalidStructure,
        MissingDeclaration,
        InvalidValue,
        FileError,
        ExportError,
        UnusedMaterial,
    ] {
        let url = code.documentation_url();
        let (_, id) = url.split_once('#').unwrap();
        let heading = format!("## {code}");
        assert_eq!(id, code.to_string().to_ascii_lowercase());
        assert_eq!(
            catalog.lines().filter(|line| *line == heading).count(),
            1,
            "{url}"
        );
        assert!(catalog.contains(&format!("<a id=\"{code}\"></a>")));
    }
}

#[test]
fn deepest_polygon_bakes_with_its_ancestors_and_one_more_level_preserves_the_file() {
    let tmp = tempdir().unwrap();
    let dir = tmp.path();
    let path = dir.join("deep.puppet");
    let output = dir.join("deep.glb");
    // Each point consumes two array levels inside the polygon block.
    let source = |groups| {
        format!(
            "{}ExtrudedPolygon step {{ points:[[0, 0], [2, 0], [0, 1]] height:1 }}{}",
            "Spatial { position_y:1 ".repeat(groups),
            "}".repeat(groups)
        )
    };
    fs::write(
        &path,
        format!(
            "{} Model {{ input:rig output:\"deep.glb\" }}",
            source(29).replacen("Spatial {", "Spatial rig {", 1)
        ),
    )
    .unwrap();
    let baked = bake(dir).arg(&path).output().unwrap();
    assert!(baked.status.success(), "{baked:?}");
    let bytes = fs::read(&output).unwrap();
    let glb = Gltf::from_slice(&bytes).unwrap();
    let scene = glb.default_scene().unwrap();
    assert_eq!(scene.nodes().len(), 1, "single chain");
    let mut node = scene.nodes().next().unwrap();
    for level in 1..=29 {
        assert_eq!(node.children().len(), 1, "one child at level {level}");
        assert_eq!(
            node.transform().decomposed().0,
            [0., 1., 0.],
            "level {level}"
        );
        node = node.children().next().unwrap();
    }
    assert_eq!(node.name(), Some("step"), "polygon at level 30");
    assert!(node.mesh().is_some(), "polygon mesh");

    fs::write(&path, source(30)).unwrap();
    let failed = bake(dir).arg(&path).output().unwrap();
    assert_eq!(failed.status.code(), Some(1), "{failed:?}");
    assert!(
        String::from_utf8_lossy(&failed.stderr).contains("P001"),
        "{failed:?}"
    );
    assert_eq!(fs::read(output).unwrap(), bytes, "previous GLB preserved");
}

#[test]
fn invalid_animation_preserves_existing_output_and_points_at_the_key() {
    let tmp = tempdir().unwrap();
    let dir = tmp.path();
    fs::write(
        dir.join("invalid.puppet"),
        r#"Sphere ball { radius:1 }
Animation hop { tracks:[lift] }
Track lift { target:ball parameter:"position_y" keys:[[0, 1], [0, 2]] }"#,
    )
    .unwrap();
    fs::write(dir.join("invalid.glb"), "previous").unwrap();
    let output = bake(dir).arg("invalid.puppet").output().unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(1), "{stderr}");
    assert!(
        stderr.contains("P005") && stderr.contains("strictly increase"),
        "{stderr}"
    );
    assert_eq!(
        fs::read(dir.join("invalid.glb")).unwrap(),
        b"previous",
        "preserve old model"
    );
}
