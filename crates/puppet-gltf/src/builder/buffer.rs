use glam::{Vec2, Vec3};
use gltf::json::{
    Accessor, Index,
    accessor::{ComponentType, GenericComponentType, Type},
    buffer::{Target, View},
    validation::Checked::Valid,
};

use super::GltfBuilder;

impl GltfBuilder {
    pub(super) fn positions(&mut self, positions: &[Vec3]) -> Index<Accessor> {
        let mut min = positions[0];
        let mut max = min;
        for &point in &positions[1..] {
            min = min.min(point);
            max = max.max(point);
        }
        let mut accessor = self.vectors(positions);
        accessor.min = Some(min.to_array().into());
        accessor.max = Some(max.to_array().into());
        self.root.push(accessor)
    }

    pub(super) fn normals(&mut self, normals: &[Vec3]) -> Index<Accessor> {
        let accessor = self.vectors(normals);
        self.root.push(accessor)
    }

    pub(super) fn uvs(&mut self, uvs: &[Vec2]) -> Index<Accessor> {
        let accessor = self.vectors(uvs);
        self.root.push(accessor)
    }

    fn vectors<const N: usize>(&mut self, vectors: &[impl AsRef<[f32; N]>]) -> Accessor {
        let kind = match N {
            2 => Type::Vec2,
            3 => Type::Vec3,
            _ => unreachable!("only UVs, positions and normals use float vectors"),
        };
        let bytes = vectors
            .iter()
            .flat_map(AsRef::as_ref)
            .copied()
            .flat_map(f32::to_le_bytes);
        let view = self.view(Some(Target::ArrayBuffer), bytes);
        accessor(view, vectors.len(), ComponentType::F32, kind)
    }

    pub(super) fn indices(&mut self, indices: &[u32]) -> Index<Accessor> {
        let bytes = indices.iter().copied().flat_map(u32::to_le_bytes);
        let view = self.view(Some(Target::ElementArrayBuffer), bytes);
        self.root.push(accessor(
            view,
            indices.len(),
            ComponentType::U32,
            Type::Scalar,
        ))
    }

    pub(super) fn samples(
        &mut self,
        kind: Type,
        count: usize,
        values: impl Iterator<Item = f32>,
    ) -> Accessor {
        let view = self.view(None, values.flat_map(f32::to_le_bytes));
        accessor(view, count, ComponentType::F32, kind)
    }

    pub(super) fn view(
        &mut self,
        target: Option<Target>,
        bytes: impl Iterator<Item = u8>,
    ) -> Index<View> {
        // Align the start of each view without counting padding as part of its data.
        let offset = self.bytes.len().next_multiple_of(4);
        self.bytes.resize(offset, 0);
        self.bytes.extend(bytes);
        self.root.push(View {
            buffer: self.buffer,
            byte_offset: Some(offset.into()),
            byte_length: (self.bytes.len() - offset).into(),
            byte_stride: None,
            target: target.map(Valid),
            name: None,
            extensions: None,
            extras: Default::default(),
        })
    }
}

fn accessor(view: Index<View>, count: usize, component: ComponentType, kind: Type) -> Accessor {
    Accessor {
        buffer_view: Some(view),
        byte_offset: None,
        count: count.into(),
        component_type: Valid(GenericComponentType(component)),
        type_: Valid(kind),
        min: None,
        max: None,
        normalized: false,
        sparse: None,
        name: None,
        extensions: None,
        extras: Default::default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alignment_padding_is_outside_both_views() {
        let mut builder = GltfBuilder::new();
        let first = builder.view(Some(Target::ArrayBuffer), [1, 2, 3].into_iter());
        let next = builder.view(Some(Target::ArrayBuffer), [4, 5].into_iter());

        assert_eq!(builder.bytes, [1, 2, 3, 0, 4, 5]);
        assert_eq!(builder.root.get(first).unwrap().byte_length.0, 3);
        let view = builder.root.get(next).unwrap();
        assert_eq!(view.byte_offset.unwrap().0, 4);
        assert_eq!(view.byte_length.0, 2);
    }
}
