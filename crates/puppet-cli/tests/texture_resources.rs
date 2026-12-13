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

#[test]
fn a_mix_can_feed_another_mix_and_an_independent_png() {
    let tmp = tempdir().unwrap();
    let art = tmp.path().join("art");
    fs::create_dir(&art).unwrap();
    fs::write(
        art.join("input.puppet"),
        r#"
        Texture {input:last width:2 height:2 output:"last.png"}
        Mix last {a:first b:dark factor:0.5}
        Texture {input:first width:2 height:2 output:"first.png"}
        Mix first {a:light b:dark}
        WhiteNoise light {scale:2}
        WhiteNoise dark {scale:2 seed:-1}
    "#,
    )
    .unwrap();
    let baked = run(tmp.path(), "bake");
    assert_eq!(baked.stdout, b"art/last.png\nart/first.png\n", "{baked:?}");
    for (name, expected) in [
        ("first.png", [70, 105, 91, 132]),
        ("last.png", [69, 146, 58, 173]),
    ] {
        let image = image::open(art.join(name)).unwrap().into_rgb8();
        let values: Vec<_> = image.pixels().map(|pixel| pixel[0]).collect();
        assert_eq!(values, expected, "{name}");
    }
}

#[test]
fn base_sources_bake_black_and_blend_passes_its_first_input_through() {
    let tmp = tempdir().unwrap();
    let art = tmp.path().join("art");
    fs::create_dir(&art).unwrap();
    fs::write(
        art.join("input.puppet"),
        r#"
        Texture {input:empty output:"empty.png" width:2 height:2}
        Texture {input:seeded output:"seeded.png" width:2 height:2}
        Texture {input:pass output:"pass.png" width:2 height:2}
        Texture {input:half output:"half.png" width:2 height:2}
        Mix half {a:empty b:pass}
        Blend pass {a:grain b:seeded}
        TextureNode empty {}
        Noise seeded {seed:42}
        WhiteNoise grain {scale:2}
    "#,
    )
    .unwrap();
    let checked = run(tmp.path(), "check");
    assert_eq!(checked.stdout, b"OK\n", "{checked:?}");
    let baked = run(tmp.path(), "bake");
    assert!(baked.status.success(), "{baked:?}");
    for (name, values) in [
        ("empty.png", [0; 4]),
        ("seeded.png", [0; 4]),
        ("pass.png", [72, 23, 157, 50]),
        ("half.png", [36, 11, 79, 25]),
    ] {
        let image = image::open(art.join(name)).unwrap().into_rgb8();
        assert_eq!(image.dimensions(), (2, 2), "{name} size");
        let expected: Vec<_> = values.into_iter().flat_map(|v| [v; 3]).collect();
        assert_eq!(image.into_raw(), expected, "{name} RGB samples");
    }
}

#[test]
fn only_exporting_classes_claim_paths_and_non_spatial_bases_preserve_parenting() {
    let tmp = tempdir().unwrap();
    let art = tmp.path().join("art");
    fs::create_dir(&art).unwrap();
    fs::write(
        art.join("input.puppet"),
        r#"
        Resource metadata {output:"unused/ignored.png"}
        Spatial rig {
            Resource {output:"rig.glb"
                TextureNode black {
                    Noise zero {
                        Blend {a:black b:zero Sphere ball {radius:1}}
                    }
                }
            }
        }
        Model {input:rig output:"rig.glb"}
    "#,
    )
    .unwrap();
    let checked = run(tmp.path(), "check");
    assert_eq!(checked.stdout, b"OK\n", "{checked:?}");
    let baked = run(tmp.path(), "bake");
    assert_eq!(baked.stdout, b"art/rig.glb\n", "{baked:?}");
    assert!(
        !art.join("unused").exists(),
        "Resource created an output directory"
    );
    let glb = gltf::Gltf::open(art.join("rig.glb")).unwrap();
    assert_eq!(glb.nodes().len(), 2, "only the group and shape are spatial");
    let root = glb.scenes().next().unwrap().nodes().next().unwrap();
    assert_eq!(
        root.children().next().unwrap().name(),
        Some("ball"),
        "nested shape"
    );
}
