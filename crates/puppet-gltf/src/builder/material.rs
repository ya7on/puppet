use gltf::json::{
    self,
    material::{PbrBaseColorFactor, PbrMetallicRoughness, StrengthFactor},
};
use puppet_core::Material;

pub(super) fn encode(material: &Material) -> json::Material {
    let [r, g, b] = material.albedo_color.0.map(linear);
    json::Material {
        name: Some(material.name.clone()),
        pbr_metallic_roughness: PbrMetallicRoughness {
            base_color_factor: PbrBaseColorFactor([r, g, b, 1.0]),
            // glTF defaults to metal. Puppet's solid colors are nonmetallic.
            metallic_factor: StrengthFactor(0.0),
            ..Default::default()
        },
        ..Default::default()
    }
}

/// glTF factors are linear, while Puppet hex literals use the sRGB transfer curve.
fn linear(channel: u8) -> f32 {
    let c = f32::from(channel) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}
