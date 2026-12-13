use puppet_core::{Resource, analyze, check, check_with_textures};
use puppet_parser::parse;

#[test]
fn a_texture_alone_uses_the_declared_defaults() {
    let doc = parse(r#"Texture {input:n output:"grain.png"} WhiteNoise n {}"#).unwrap();
    let analysis = analyze(&doc).unwrap();
    assert_eq!(analysis.models().count(), 0, "no implicit model");
    let Some(Resource::Texture(texture)) = analysis.resources().next() else {
        panic!("missing PNG export")
    };
    assert_eq!(
        texture.size().dimensions(),
        (512, 512),
        "default dimensions"
    );
    let image = texture.render();
    for (x, value) in [(0, 72), (1, 72), (2, 23)] {
        assert_eq!(
            image.get_pixel(x, 0).0,
            [value; 3],
            "default seed and scale at {x}"
        );
    }
}

#[test]
fn texture_blocks_preserve_spatial_parenting_and_batch_order() {
    let doc = parse(
        r#"
        Model {input:rig output:"rig.glb"}
        Spatial rig {
            Texture {input:n output:"wide.png" width:4096
                WhiteNoise n {scale:4294967295 Sphere part {radius:1}}
            }
        }
        Texture {input:n output:"small.png" width:1 height:1}
    "#,
    )
    .unwrap();
    let report = check_with_textures(&doc).unwrap();
    assert_eq!(
        report.outputs,
        ["wide.png", "small.png", "rig.glb"],
        "PNG first"
    );
    assert!(report.textures.is_empty(), "no external maps");
    let analysis = analyze(&doc).unwrap();
    let scene = analysis.models().next().unwrap().scene();
    assert_eq!(
        scene.nodes()[0].children[0].index(),
        1,
        "transparent resource blocks"
    );
}

#[test]
fn both_analysis_modes_reject_invalid_and_unused_texture_declarations() {
    for (bad, reason) in [
        ("Noise {seed:1.5}", "integer"),
        ("TextureNode {seed:1}", "Unknown property"),
        ("Noise same {} TextureNode same {}", "Duplicate name"),
        (
            r#"Resource {output:"reserved.png"}"#,
            "Expected at least one",
        ),
        ("WhiteNoise n {}", "Expected at least one"),
        ("WhiteNoise n {scale:0}", "positive"),
        ("WhiteNoise n {scale:4294967296}", "4294967295"),
        (r#"Texture {input:n} WhiteNoise n {}"#, "'output'"),
        (r#"Texture {output:"x.png"}"#, "'input'"),
        (
            r#"Texture {input:s output:"x.png"} Sphere s {radius:1}"#,
            "Expected TextureNode",
        ),
        (
            r#"Texture {input:n output:"x.png" width:0} WhiteNoise n {}"#,
            "positive",
        ),
        (
            r#"Texture {input:n output:"x.png" height:4097} WhiteNoise n {}"#,
            "4096",
        ),
        (
            r#"Texture {input:n output:"out"} WhiteNoise n {} Model {input:s output:"out"} Sphere s {radius:1}"#,
            "Duplicate output",
        ),
    ] {
        let doc = parse(bad).unwrap();
        let errors = check(&doc).unwrap_err();
        assert_eq!(errors, analyze(&doc).unwrap_err(), "{bad}");
        assert!(errors[0].message.contains(reason), "{bad}: {errors:?}");
    }
}
