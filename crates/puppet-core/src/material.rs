//! Surface materials shared by scene nodes.

/// Opaque sRGB components in red, green, blue order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color(pub [u8; 3]);

impl Color {
    pub const WHITE: Self = Self([255; 3]);
}

#[derive(Debug, PartialEq)]
pub struct Material {
    /// Only the shared default material has no name.
    pub name: Option<String>,
    pub albedo_color: Color,
    /// From nonmetal (0) to metal (1).
    pub metallic: f32,
    /// From smooth (0) to rough (1).
    pub roughness: f32,
}

impl Material {
    pub(crate) const DEFAULT: Self = Self {
        name: None,
        albedo_color: Color::WHITE,
        metallic: 0.,
        roughness: 1.,
    };
}

/// Index into the materials of a single scene, preserved during meshing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MaterialId(pub(crate) usize);

impl MaterialId {
    pub fn index(self) -> usize {
        self.0
    }
}
