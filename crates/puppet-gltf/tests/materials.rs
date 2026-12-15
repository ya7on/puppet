use gltf::Gltf;
use puppet_core::analyze_scene;
use puppet_gltf::write_glb;
use puppet_parser::parse;

fn bake(source: &str) -> Gltf {
    let scene = analyze_scene(&parse(source).unwrap())
        .unwrap()
        .into_scene()
        .into_meshes();
    let mut bytes = Vec::new();
    write_glb(&scene, &mut bytes).unwrap();
    Gltf::from_slice(&bytes).unwrap()
}

#[track_caller]
fn material_indices(glb: &Gltf) -> Vec<usize> {
    let mut indices = Vec::new();
    for mesh in glb.meshes() {
        let mut primitives = mesh.primitives();
        assert_eq!(
            primitives.len(),
            1,
            "primitive count on mesh {}",
            mesh.index()
        );
        let material = primitives.next().unwrap().material();
        let Some(index) = material.index() else {
            panic!("missing material on mesh {}", mesh.index());
        };
        indices.push(index);
    }
    indices
}

#[test]
fn red_cube_has_one_opaque_nonmetallic_material_and_no_textures() {
    let glb = bake(include_str!("../../../examples/red_cube.puppet"));
    assert_eq!(glb.materials().len(), 1);
    assert_eq!(glb.textures().len(), 0);
    let mesh = glb.meshes().next().unwrap();
    let material = mesh.primitives().next().unwrap().material();
    assert_eq!(material.name(), Some("red"));
    assert_eq!(material.alpha_mode(), gltf::material::AlphaMode::Opaque);
    let pbr = material.pbr_metallic_roughness();
    assert_eq!(pbr.base_color_factor(), [1., 0., 0., 1.]);
    assert_eq!(pbr.metallic_factor(), 0.);
    assert_eq!(pbr.roughness_factor(), 1.);
}

#[test]
fn all_srgb_levels_round_to_the_nearest_linear_f32() {
    use std::fmt::Write;

    fn reference(channel: u8) -> f32 {
        let c = f64::from(channel) / 255.0;
        let linear = if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        };
        linear as f32
    }

    let colors = (0..=u8::MAX).map(|x| [x, !x, x.rotate_left(1)]);
    let mut source = String::new();
    for [r, g, b] in colors.clone() {
        writeln!(
            source,
            "Material m{r} {{albedo_color:#{r:02X}{g:02X}{b:02X} metallic:0.25 roughness:0.75}}
             Plane {{width:1 depth:1 material:m{r}}}"
        )
        .unwrap();
    }

    let glb = bake(&source);
    assert_eq!(glb.materials().len(), colors.len());
    for (material, rgb) in glb.materials().zip(colors) {
        let pbr = material.pbr_metallic_roughness();
        let [r, g, b] = rgb.map(reference);
        assert_eq!(pbr.base_color_factor(), [r, g, b, 1.0], "{rgb:?}");
        assert_eq!(pbr.metallic_factor(), 0.25);
        assert_eq!(pbr.roughness_factor(), 0.75);
    }
}

#[test]
fn shared_colors_are_linearized_once_and_unused_resources_are_omitted() {
    let glb = bake(
        "Box a {width:1 height:1 depth:1 material:tint}
         Material unused {}
         Material {}
         Material white {}
         Box b {width:1 height:1 depth:1 material:white}
         Material tint {albedo_color:#0a0B80}
         Cylinder c {radius_top:0.5 radius_bottom:1 height:1 material:tint}
         Box d {width:1 height:1 depth:1}",
    );
    assert_eq!(glb.materials().len(), 3);
    assert_eq!(glb.nodes().len(), 4);
    assert_eq!(
        material_indices(&glb),
        [0, 1, 0, 2],
        "shared tint and implicit default"
    );
    let mut materials = glb.materials();
    let tint = materials.next().unwrap();
    assert_eq!(tint.name(), Some("tint"));
    let rgba = tint.pbr_metallic_roughness().base_color_factor();
    for (actual, expected) in rgba
        .into_iter()
        .zip([0.00303527, 0.00334654, 0.2158605, 1.])
    {
        assert!((actual - expected).abs() < 1e-7, "{rgba:?}");
    }
    assert_eq!(
        materials
            .next()
            .unwrap()
            .pbr_metallic_roughness()
            .base_color_factor(),
        [1.; 4]
    );
}

#[test]
fn omitted_empty_and_explicit_defaults_match_but_keep_distinct_identities() {
    let glb = bake(
        "Box {width:1 height:1 depth:1}
         Plane {width:1 depth:1}
         Cylinder {radius_top:1 radius_bottom:1 height:1}
         Sphere {radius:1}
         Capsule {radius:1 height:2}
         Sphere {radius:1 material:empty}
         Sphere {radius:1 material:explicit}
         Material empty {}
         Material explicit {roughness:1 albedo_color:#FFFFFF metallic:0}",
    );
    assert_eq!(
        material_indices(&glb),
        [0, 0, 0, 0, 0, 1, 2],
        "only implicit materials share an index"
    );
    let names: Vec<_> = glb.materials().map(|material| material.name()).collect();
    assert_eq!(
        names,
        [None, Some("empty"), Some("explicit")],
        "resource names"
    );
    for material in glb.materials() {
        let pbr = material.pbr_metallic_roughness();
        assert_eq!(
            pbr.base_color_factor(),
            [1.; 4],
            "color of {:?}",
            material.name()
        );
        assert_eq!(
            pbr.metallic_factor(),
            0.,
            "metallic of {:?}",
            material.name()
        );
        assert_eq!(
            pbr.roughness_factor(),
            1.,
            "roughness of {:?}",
            material.name()
        );
    }
}

#[test]
fn metallic_and_roughness_round_trip_independently_as_linear_factors() {
    let glb = bake(
        "Material mixed {roughness:0.75 metallic:0.25}
         Material smooth {roughness:0}
         Material metal {metallic:1}
         Sphere {radius:1 material:metal}
         Sphere {radius:1 material:smooth}
         Sphere {radius:1 material:mixed}",
    );
    let surfaces: Vec<_> = glb
        .materials()
        .map(|material| {
            let pbr = material.pbr_metallic_roughness();
            (
                material.name(),
                pbr.metallic_factor(),
                pbr.roughness_factor(),
            )
        })
        .collect();
    assert_eq!(
        surfaces,
        [
            (Some("metal"), 1., 1.),
            (Some("smooth"), 0., 0.),
            (Some("mixed"), 0.25, 0.75),
        ],
        "named surfaces in first-use order, without an implicit material"
    );
}

#[test]
fn a_missing_texture_set_fails_before_writing() {
    for property in ["albedo_texture", "metallic_texture", "roughness_texture"] {
        let doc = parse(&format!(
            r#"Material m {{ {property}:"iron.png" }} Sphere {{radius:1 material:m}}"#
        ))
        .unwrap();
        let scene = analyze_scene(&doc).unwrap().into_scene().into_meshes();
        let mut output = Vec::new();
        let error = write_glb(&scene, &mut output).unwrap_err();
        assert!(matches!(error, puppet_gltf::ExportError::Texture(_)));
        assert!(error.to_string().contains("iron.png"));
        assert!(output.is_empty());
    }
}

#[test]
fn repeated_paths_read_once_even_across_texture_roles() {
    let doc = parse(
        r#"
        Material a { albedo_texture:"tile.png" metallic_texture:"tile.png" }
        Material b { roughness_texture:"tile.png" }
        Plane { width:1 depth:1 material:a }
        Sphere { radius:1 material:b }
    "#,
    )
    .unwrap();
    let analysis = analyze_scene(&doc).unwrap();
    let mut reads = Vec::new();
    let textures = puppet_gltf::Textures::load(analysis.material_textures(), |path| {
        reads.push(path.to_owned());
        let mut bytes = std::io::Cursor::new(Vec::new());
        image::GrayImage::new(1, 1)
            .write_to(&mut bytes, image::ImageFormat::Png)
            .unwrap();
        Ok(bytes.into_inner())
    })
    .unwrap();
    assert_eq!(reads, ["tile.png"]);
    let mut bytes = Vec::new();
    puppet_gltf::write_glb_with_textures(
        &analysis.into_scene().into_meshes(),
        &textures,
        &mut bytes,
    )
    .unwrap();
    let glb = Gltf::from_slice(&bytes).unwrap();
    assert_eq!(glb.textures().len(), 3);
}

#[test]
fn pending_images_require_matching_pixels_before_export() {
    use puppet_gltf::{TextureInput, Textures, write_glb_with_textures};
    use std::sync::Arc;

    let doc =
        parse(r#"Material m {albedo_texture:"generated"} Plane {width:1 depth:1 material:m}"#)
            .unwrap();
    let analysis = analyze_scene(&doc).unwrap();
    let mut textures = Textures::prepare(analysis.material_textures(), |_| {
        Ok(TextureInput::Pending {
            width: 2,
            height: 1,
        })
    })
    .unwrap();
    let scene = analysis.into_scene().into_meshes();
    let mut bytes = Vec::new();
    let missing = write_glb_with_textures(&scene, &textures, &mut bytes).unwrap_err();
    assert!(missing.to_string().contains("Missing pixels"), "{missing}");
    assert!(bytes.is_empty(), "no partial GLB");
    let wrong = textures
        .supply("generated", Arc::new(image::RgbImage::new(1, 2)))
        .unwrap_err();
    assert!(wrong.contains("dimensions"), "{wrong}");
    let pixels = Arc::new(image::RgbImage::new(2, 1));
    textures.supply("generated", pixels.clone()).unwrap();
    let repeated = textures.supply("generated", pixels).unwrap_err();
    assert!(repeated.contains("No pending"), "{repeated}");
    write_glb_with_textures(&scene, &textures, &mut bytes).unwrap();
    assert_eq!(
        Gltf::from_slice(&bytes).unwrap().images().count(),
        1,
        "resolved image"
    );
}

#[test]
fn embedded_albedo_uses_only_the_pixels_inside_the_declared_raster() {
    use puppet_gltf::{TextureInput, Textures, write_glb_with_textures};

    let doc =
        parse(r#"Material m { albedo_texture:"a" } Plane {width:1 depth:1 material:m}"#).unwrap();
    let analysis = analyze_scene(&doc).unwrap();
    let mut textures = Textures::prepare(analysis.material_textures(), |_| {
        Ok(TextureInput::Pending {
            width: 1,
            height: 1,
        })
    })
    .unwrap();
    // A valid RgbImage may have more backing bytes than its pixels require.
    let pixels = image::RgbImage::from_raw(1, 1, vec![1, 2, 3, 99]).unwrap();
    textures.supply("a", pixels.into()).unwrap();
    let mut bytes = Vec::new();
    write_glb_with_textures(&analysis.into_scene().into_meshes(), &textures, &mut bytes).unwrap();

    let glb = Gltf::from_slice(&bytes).unwrap();
    let gltf::image::Source::View { view, .. } = glb.images().next().unwrap().source() else {
        panic!("expected an embedded albedo");
    };
    let png = &glb.blob.as_ref().unwrap()[view.offset()..view.offset() + view.length()];
    let decoded = image::load_from_memory(png).unwrap().into_rgb8();
    assert_eq!(decoded.into_raw(), [1, 2, 3], "only the declared pixel");
}

#[test]
fn an_empty_deferred_texture_is_invalid_even_without_pixels() {
    let doc =
        parse(r#"Material m {roughness_texture:"empty"} Sphere {radius:1 material:m}"#).unwrap();
    let analysis = analyze_scene(&doc).unwrap();
    let result = puppet_gltf::Textures::prepare(analysis.material_textures(), |_| {
        Ok(puppet_gltf::TextureInput::Pending {
            width: 0,
            height: 1,
        })
    });
    assert!(matches!(result,Err(message) if message.contains("Empty texture 'empty'")));
}
