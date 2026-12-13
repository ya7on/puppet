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
