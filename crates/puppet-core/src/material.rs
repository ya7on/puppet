//! Solid surface colors shared by scene nodes.

/// Opaque sRGB components in red, green, blue order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color(pub [u8; 3]);

impl Color {
    pub const WHITE: Self = Self([255; 3]);
}

#[derive(Debug, PartialEq, Eq)]
pub struct Material {
    pub name: String,
    pub albedo_color: Color,
}

/// Index into the materials of a single scene, preserved during meshing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MaterialId(pub(crate) usize);

impl MaterialId {
    pub fn index(self) -> usize {
        self.0
    }
}
