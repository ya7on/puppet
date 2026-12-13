use gltf::json::{
    self,
    material::{PbrBaseColorFactor, PbrMetallicRoughness, StrengthFactor},
};
use puppet_core::Material;

pub(super) fn encode(
    material: &Material,
    base_color_texture: Option<json::texture::Info>,
    metallic_roughness_texture: Option<json::texture::Info>,
) -> json::Material {
    let [r, g, b] = material.albedo_color.0.map(linear);
    json::Material {
        name: material.name.clone(),
        pbr_metallic_roughness: PbrMetallicRoughness {
            base_color_texture,
            metallic_roughness_texture,
            base_color_factor: PbrBaseColorFactor([r, g, b, 1.0]),
            metallic_factor: StrengthFactor(material.metallic),
            roughness_factor: StrengthFactor(material.roughness),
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
