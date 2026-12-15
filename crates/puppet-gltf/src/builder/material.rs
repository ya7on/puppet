use gltf::json::{
    self,
    material::{PbrBaseColorFactor, PbrMetallicRoughness, StrengthFactor},
};
use palette::Srgb;
use puppet_core::Material;

pub(super) fn encode(
    material: &Material,
    base_color_texture: Option<json::texture::Info>,
    metallic_roughness_texture: Option<json::texture::Info>,
) -> json::Material {
    // Normalize before decoding to avoid the lower precision of the u8 lookup table.
    let color = Srgb::from(material.albedo_color.0).into_format::<f64>();
    let [r, g, b]: [f32; 3] = color.into_linear::<f64>().into_format().into();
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
