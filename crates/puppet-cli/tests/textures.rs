use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

use gltf::{Gltf, image::Source};
use image::{GrayImage, RgbImage};
use tempfile::tempdir;

fn run(directory: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_puppet"))
        .current_dir(directory)
        .env_remove("PUPPET_OUTPUT")
        .args(args)
        .output()
        .unwrap()
}

fn pixels(glb: &Gltf, info: gltf::texture::Info<'_>) -> RgbImage {
    assert_eq!(info.tex_coord(), 0);
    let Source::View { view, mime_type } = info.texture().source().source() else {
        panic!("expected an embedded texture")
    };
    assert_eq!(mime_type, "image/png");
    assert_eq!(view.offset() % 4, 0);
    assert_eq!(view.target(), None);
    let bytes = &glb.blob.as_ref().unwrap()[view.offset()..][..view.length()];
    image::load_from_memory(bytes).unwrap().into_rgb8()
}

#[test]
fn embeds_relative_maps_once_and_preserves_linear_samples_and_tints() {
    let tmp = tempdir().unwrap();
    let dir = tmp.path().join("models");
    fs::create_dir(&dir).unwrap();
    let color = RgbImage::from_raw(1, 1, vec![128, 64, 32]).unwrap();
    color.save(dir.join("blue paint.png")).unwrap();
    for (path, values) in [("metal.png", vec![0, 127]), ("rough.png", vec![200, 255])] {
        GrayImage::from_raw(2, 1, values)
            .unwrap()
            .save(dir.join(path))
            .unwrap();
    }
    fs::write(
        dir.join("test.puppet"),
        r#"
        Material paint {
            albedo_texture:"blue paint.png" albedo_color:#00FFFF
            metallic_texture:"metal.png" roughness_texture:"rough.png"
        }
        Material muted {
            metallic:0 roughness:0.25
            metallic_texture:"metal.png" roughness_texture:"rough.png"
            albedo_texture:"blue paint.png"
        }
        Material unused { albedo_texture:"rough.png" }
        Model { input:root output:"../out/model.glb" }
        Spatial root { Plane { width:1 depth:1 material:paint }
        Sphere { radius:1 material:muted } }
    "#,
    )
    .unwrap();
    let check = run(tmp.path(), &["check", "models/test.puppet"]);
    assert_eq!(check.stdout, b"OK\n", "{check:?}");
    assert!(!tmp.path().join("out").exists());
    let result = run(tmp.path(), &["bake", "models/test.puppet"]);
    assert!(result.status.success(), "{result:?}");
    let glb = Gltf::open(tmp.path().join("out/model.glb")).unwrap();
    assert_eq!(glb.materials().len(), 2);
    assert_eq!(glb.textures().len(), 2);
    assert_eq!(glb.images().len(), 2);
    for (i, material) in glb.materials().enumerate() {
        let pbr = material.pbr_metallic_roughness();
        assert_eq!(pbr.metallic_factor(), [1., 0.][i]);
        assert_eq!(pbr.roughness_factor(), [1., 0.25][i]);
        assert_eq!(pbr.base_color_factor(), [[0., 1., 1., 1.], [1.; 4]][i]);
        assert_eq!(pixels(&glb, pbr.base_color_texture().unwrap()), color);
        let packed = pixels(&glb, pbr.metallic_roughness_texture().unwrap());
        assert_eq!(packed.into_raw(), [255, 200, 0, 255, 255, 127]);
    }
}

#[test]
fn lone_maps_leave_the_other_factor_unchanged() {
    let tmp = tempdir().unwrap();
    let dir = tmp.path();
    RgbImage::from_raw(1, 1, vec![91, 11, 17])
        .unwrap()
        .save(dir.join("map.png"))
        .unwrap();
    GrayImage::from_pixel(2, 2, image::Luma([99]))
        .save(dir.join("gray.jpg"))
        .unwrap();
    fs::write(
        dir.join("test.puppet"),
        r#"
        Material a { metallic_texture:"map.png" roughness:0.5 }
        Material b { roughness_texture:"map.png" metallic:0.2 albedo_texture:"gray.jpg" }
        Model {input:root output:"test.glb"} Spatial root { Sphere {radius:1 material:a}
        Sphere {radius:1 material:b} }
    "#,
    )
    .unwrap();
    let result = run(dir, &["bake", "test.puppet"]);
    assert!(result.status.success(), "{result:?}");
    let glb = Gltf::open(dir.join("test.glb")).unwrap();
    let mut materials = glb.materials();
    let a = materials.next().unwrap().pbr_metallic_roughness();
    assert_eq!(a.roughness_factor(), 0.5);
    assert!(a.base_color_texture().is_none());
    assert_eq!(
        pixels(&glb, a.metallic_roughness_texture().unwrap()).into_raw(),
        [255, 255, 91]
    );
    let b = materials.next().unwrap().pbr_metallic_roughness();
    assert_eq!(b.metallic_factor(), 0.2);
    assert_eq!(
        pixels(&glb, b.metallic_roughness_texture().unwrap()).into_raw(),
        [255, 91, 255]
    );
    assert_eq!(
        pixels(&glb, b.base_color_texture().unwrap()).dimensions(),
        (2, 2)
    );
}

#[test]
fn both_commands_reject_bad_texture_inputs_before_writing() {
    let tmp = tempdir().unwrap();
    let dir = tmp.path();
    fs::write(dir.join("bad.png"), b"invalid").unwrap();
    GrayImage::new(2, 1).save(dir.join("a.png")).unwrap();
    GrayImage::new(1, 2).save(dir.join("b.png")).unwrap();
    fs::write(dir.join("test.glb"), b"previous").unwrap();
    for (properties, reason) in [
        (r#"albedo_texture:".""#, "regular image file"),
        (
            r#"albedo_texture:"missing.png""#,
            "Cannot read 'missing.png'",
        ),
        (r#"roughness_texture:"bad.png""#, "Cannot decode 'bad.png'"),
        (
            r#"roughness_texture:"a.png" metallic_texture:"b.png""#,
            "same dimensions",
        ),
    ] {
        fs::write(
            dir.join("test.puppet"),
            format!("Material unused {{ {properties} }} Sphere ball {{radius:1}} Model {{input:ball output:\"test.glb\"}}"),
        )
        .unwrap();
        for command in ["check", "bake"] {
            let result = run(dir, &[command, "test.puppet"]);
            assert_eq!(result.status.code(), Some(1));
            assert!(result.stdout.is_empty());
            let stderr = String::from_utf8(result.stderr).unwrap();
            assert!(
                stderr.contains("error[P006]") && stderr.contains(reason),
                "{stderr}"
            );
            assert_eq!(fs::read(dir.join("test.glb")).unwrap(), b"previous");
        }
    }
}

#[test]
fn output_cannot_replace_an_input_texture() {
    let tmp = tempdir().unwrap();
    let dir = tmp.path();
    GrayImage::new(1, 1).save(dir.join("map.png")).unwrap();
    let original = fs::read(dir.join("map.png")).unwrap();
    fs::write(
        dir.join("test.puppet"),
        r#"Material m {albedo_texture:"map.png"} Sphere ball {radius:1 material:m} Model {input:ball output:"new/../map.png"}"#,
    )
    .unwrap();
    let result = run(dir, &["bake", "test.puppet"]);
    assert_eq!(result.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&result.stderr).contains("overwrite a texture"));
    assert_eq!(fs::read(dir.join("map.png")).unwrap(), original);
}

#[test]
fn newly_rendered_maps_win_over_stale_files_and_feed_multiple_models() {
    let tmp = tempdir().unwrap();
    let dir = tmp.path().join("art");
    fs::create_dir(&dir).unwrap();
    GrayImage::from_raw(2, 1, vec![11, 23])
        .unwrap()
        .save(dir.join("metal.png"))
        .unwrap();
    fs::write(
        dir.join("scene.puppet"),
        r#"
        Model {input:part output:"first.glb"}
        Model {input:part output:"second.glb"}
        Material finish {
            albedo_texture:"./maps/paint.png"
            metallic_texture:"metal.png"
            roughness_texture:"maps/../maps/paint.png"
        }
        Sphere part {radius:1 material:finish}
        Texture {input:mix output:"maps/paint.png" width:2 height:1}
        Mix mix {a:large b:small}
        WhiteNoise large {scale:2}
        WhiteNoise small {scale:2 seed:-1}
    "#,
    )
    .unwrap();
    let png = dir.join("maps/paint.png");
    for stale in [false, true] {
        if stale {
            fs::write(&png, b"corrupt previous PNG").unwrap();
        }
        let checked = run(tmp.path(), &["check", "art/scene.puppet"]);
        assert_eq!(checked.stdout, b"OK\n", "{checked:?}");
        if stale {
            assert_eq!(
                fs::read(&png).unwrap(),
                b"corrupt previous PNG",
                "check preserves stale file"
            );
        } else {
            assert!(!dir.join("maps").exists(), "check creates no parent");
        }
        let result = run(tmp.path(), &["bake", "art/scene.puppet"]);
        assert_eq!(
            result.stdout, b"art/maps/paint.png\nart/first.glb\nart/second.glb\n",
            "{result:?}"
        );
        let standalone = image::open(&png).unwrap().into_rgb8();
        assert_eq!(
            standalone.as_raw(),
            &[91, 91, 91, 132, 132, 132],
            "newly rendered, stale={stale}"
        );
        for name in ["first.glb", "second.glb"] {
            let glb = Gltf::open(dir.join(name)).unwrap();
            let pbr = glb.materials().next().unwrap().pbr_metallic_roughness();
            assert_eq!(
                pixels(&glb, pbr.base_color_texture().unwrap()),
                standalone,
                "{name} albedo"
            );
            let packed = pixels(&glb, pbr.metallic_roughness_texture().unwrap());
            assert_eq!(
                packed.into_raw(),
                [255, 91, 11, 255, 132, 23],
                "{name} mixed scalars"
            );
        }
    }
}

#[test]
fn generated_and_external_sizes_are_checked_before_any_writes_even_for_unused_materials() {
    let tmp = tempdir().unwrap();
    let dir = tmp.path();
    GrayImage::new(1, 1).save(dir.join("external.png")).unwrap();
    fs::write(dir.join("old.glb"), b"previous").unwrap();
    for metal in ["external.png", "out/metal.png"] {
        fs::write(
            dir.join("scene.puppet"),
            format!(
                r#"
            WhiteNoise source {{}}
            Texture {{input:source output:"out/rough.png" width:2 height:1}}
            Texture {{input:source output:"out/metal.png" width:1 height:1}}
            Material unused {{metallic_texture:"{metal}" roughness_texture:"out/rough.png"}}
            Model {{input:part output:"old.glb"}} Sphere part {{radius:1}}
        "#
            ),
        )
        .unwrap();
        for command in ["check", "bake"] {
            let result = run(dir, &[command, "scene.puppet"]);
            let stderr = String::from_utf8(result.stderr).unwrap();
            assert_eq!(result.status.code(), Some(1), "{command} {metal}");
            assert!(
                stderr.contains("P006")
                    && stderr.contains("same dimensions")
                    && stderr.contains(metal),
                "{stderr}"
            );
            assert!(!dir.join("out").exists(), "{command} created outputs");
            assert_eq!(
                fs::read(dir.join("old.glb")).unwrap(),
                b"previous",
                "{command} touched GLB"
            );
        }
    }
}

#[cfg(unix)]
#[test]
fn material_links_find_generated_maps_before_the_first_bake() {
    use std::os::unix::fs::symlink;
    let tmp = tempdir().unwrap();
    let dir = tmp.path();
    fs::create_dir(dir.join("links")).unwrap();
    symlink("../maps/paint.png", dir.join("links/color.png")).unwrap();
    symlink(dir.join("links/color.png"), dir.join("alias.png")).unwrap();
    fs::write(
        dir.join("scene.puppet"),
        r#"
        WhiteNoise grain {scale:1}
        Texture {input:grain output:"maps/paint.png" width:1 height:1}
        Material paint {albedo_texture:"alias.png" metallic_texture:"links/color.png"}
        Sphere part {radius:1 material:paint}
        Model {input:part output:"part.glb"}
    "#,
    )
    .unwrap();

    let check = run(dir, &["check", "scene.puppet"]);
    assert_eq!(check.stdout, b"OK\n", "{check:?}");
    assert!(!dir.join("maps").exists(), "check created a directory");
    let bake = run(dir, &["bake", "scene.puppet"]);
    assert!(bake.status.success(), "{bake:?}");
    let glb = Gltf::open(dir.join("part.glb")).unwrap();
    let pbr = glb.materials().next().unwrap().pbr_metallic_roughness();
    let png = image::open(dir.join("maps/paint.png")).unwrap().into_rgb8();
    assert_eq!(
        pixels(&glb, pbr.base_color_texture().unwrap()),
        png,
        "chained link"
    );
    let packed = pixels(&glb, pbr.metallic_roughness_texture().unwrap());
    assert_eq!(
        packed[(0, 0)][2],
        png[(0, 0)][0],
        "relative link to the metal map"
    );
}

#[cfg(unix)]
#[test]
fn unresolved_material_links_still_report_external_input_errors() {
    use std::os::unix::fs::symlink;
    let tmp = tempdir().unwrap();
    let dir = tmp.path();
    symlink("cycle.png", dir.join("cycle.png")).unwrap();
    symlink("missing.png", dir.join("broken.png")).unwrap();
    for name in ["cycle.png", "broken.png"] {
        fs::write(
            dir.join("scene.puppet"),
            format!(
                r#"
            Noise grain {{}}
            Texture {{input:grain output:"out/map.png"}}
            Material paint {{albedo_texture:"{name}"}}
        "#
            ),
        )
        .unwrap();
        for command in ["check", "bake"] {
            let result = run(dir, &[command, "scene.puppet"]);
            let stderr = String::from_utf8_lossy(&result.stderr);
            assert_eq!(result.status.code(), Some(1), "{command} {name}");
            assert!(
                stderr.contains("P006") && stderr.contains(name),
                "{command}: {stderr}"
            );
            assert!(
                !dir.join("out").exists(),
                "{command} created an output directory"
            );
        }
    }
}

#[cfg(unix)]
#[test]
fn generated_paths_use_parent_aliases_but_protect_external_symlink_targets() {
    use std::os::unix::fs::symlink;
    let tmp = tempdir().unwrap();
    let dir = tmp.path();
    fs::create_dir(dir.join("maps")).unwrap();
    symlink("maps", dir.join("alias")).unwrap();
    let scene = r#"
        WhiteNoise grain {scale:1}
        Texture {input:grain output:"maps/m.png" width:1 height:1}
        Material m {metallic_texture:"alias/m.png"}
        Model {input:part output:"test.glb"} Sphere part {radius:1 material:m}
    "#;
    fs::write(dir.join("scene.puppet"), scene).unwrap();
    let result = run(dir, &["bake", "scene.puppet"]);
    assert!(result.status.success(), "{result:?}");
    let glb = Gltf::open(dir.join("test.glb")).unwrap();
    let pbr = glb.materials().next().unwrap().pbr_metallic_roughness();
    assert_eq!(
        pixels(&glb, pbr.metallic_roughness_texture().unwrap()).into_raw(),
        [255, 255, 72],
        "generated metal"
    );
    symlink("maps/m.png", dir.join("other.png")).unwrap();
    fs::write(
        dir.join("scene.puppet"),
        scene.replace("alias/m.png", "other.png"),
    )
    .unwrap();
    let result = run(dir, &["check", "scene.puppet"]);
    assert!(
        result.status.success(),
        "input link to generated output: {result:?}"
    );
    fs::write(
        dir.join("scene.puppet"),
        scene.replace("maps/m.png", "other.png"),
    )
    .unwrap();
    for command in ["check", "bake"] {
        let result = run(dir, &[command, "scene.puppet"]);
        assert!(
            String::from_utf8_lossy(&result.stderr).contains("overwrite a texture"),
            "{command}: {result:?}"
        );
        assert!(
            dir.join("other.png").is_symlink(),
            "{command} replaced the link"
        );
    }
}
