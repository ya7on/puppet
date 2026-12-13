use std::{
    fs,
    path::Path,
    process::{Command, Output},
};
use tempfile::tempdir;

fn run(dir: &Path, command: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_puppet"))
        .current_dir(dir)
        .args([command, "art/input.puppet"])
        .output()
        .unwrap()
}

#[test]
fn texture_only_documents_check_without_writing_and_bake_reproducibly() {
    let tmp = tempdir().unwrap();
    let art = tmp.path().join("art");
    fs::create_dir(&art).unwrap();
    fs::write(
        art.join("input.puppet"),
        r#"
        Texture {input:n output:"out/grain.png" width:2 height:2}
        WhiteNoise n {seed:-1 scale:2}
    "#,
    )
    .unwrap();
    let checked = run(tmp.path(), "check");
    assert_eq!(checked.stdout, b"OK\n", "{checked:?}");
    assert!(
        !art.join("out").exists(),
        "check created an output directory"
    );
    for pass in 1..=2 {
        let baked = run(tmp.path(), "bake");
        assert_eq!(
            baked.stdout, b"art/out/grain.png\n",
            "pass {pass}: {baked:?}"
        );
        let pixels = image::open(art.join("out/grain.png")).unwrap().into_rgb8();
        assert_eq!(pixels.dimensions(), (2, 2), "pass {pass}");
        let values: Vec<_> = pixels.pixels().map(|pixel| pixel[0]).collect();
        assert_eq!(values, [68, 187, 25, 214], "pass {pass}");
    }
}

#[test]
fn mixed_batches_validate_all_paths_before_replacing_existing_files() {
    let tmp = tempdir().unwrap();
    let art = tmp.path().join("art");
    fs::create_dir(&art).unwrap();
    let valid = r#"
        Model {input:part output:"part.glb"}
        Sphere part {radius:1}
        Texture {input:n output:"grain.png" width:1 height:1}
        WhiteNoise n {}
    "#;
    fs::write(
        art.join("input.puppet"),
        valid.replace("part.glb", "./grain.png"),
    )
    .unwrap();
    fs::write(art.join("grain.png"), "keep").unwrap();
    for command in ["check", "bake"] {
        let failed = run(tmp.path(), command);
        assert_eq!(failed.status.code(), Some(1), "{command}: {failed:?}");
        assert!(
            String::from_utf8_lossy(&failed.stderr).contains("P006"),
            "{command}: {failed:?}"
        );
        assert_eq!(
            fs::read(art.join("grain.png")).unwrap(),
            b"keep",
            "{command}"
        );
    }
    fs::write(art.join("input.puppet"), valid).unwrap();
    let result = run(tmp.path(), "bake");
    assert_eq!(
        result.stdout, b"art/grain.png\nart/part.glb\n",
        "{result:?}"
    );
    gltf::Gltf::open(art.join("part.glb")).unwrap();
    image::open(art.join("grain.png")).unwrap();
}
