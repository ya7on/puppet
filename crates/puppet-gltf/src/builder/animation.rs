//! One sampler and channel per local transform property.
use super::{GltfBuilder, rotation};
use gltf::json::{
    self, Index,
    accessor::Type,
    animation::{Channel, Interpolation, Property, Sampler, Target},
    validation::Checked::Valid,
};
use puppet_core::{Animation, Keyframe, TransformProperty};

impl GltfBuilder {
    pub(super) fn animation(&mut self, source: &Animation, nodes: &[Index<json::Node>]) {
        let mut samplers = Vec::new();
        let mut channels = Vec::new();
        for channel in &source.channels {
            let keys = &channel.keys;
            let mut times = self.samples(Type::Scalar, keys.len(), keys.iter().map(|k| k.time));
            times.min = Some([keys[0].time].into());
            times.max = Some([keys.last().unwrap().time].into());
            let input = self.root.push(times);
            let (property, values) = match channel.property {
                TransformProperty::Rotation => (
                    Property::Rotation,
                    self.samples(Type::Vec4, keys.len(), rotations(keys)),
                ),
                transform => {
                    let property = if transform == TransformProperty::Position {
                        Property::Translation
                    } else {
                        Property::Scale
                    };
                    (
                        property,
                        self.samples(Type::Vec3, keys.len(), keys.iter().flat_map(|k| k.value)),
                    )
                }
            };
            let sampler = Index::new(samplers.len() as u32);
            samplers.push(Sampler {
                input,
                output: self.root.push(values),
                interpolation: Valid(Interpolation::Linear),
                extensions: None,
                extras: Default::default(),
            });
            channels.push(Channel {
                sampler,
                target: Target {
                    node: nodes[channel.target.index()],
                    path: Valid(property),
                    extensions: None,
                    extras: Default::default(),
                },
                extensions: None,
                extras: Default::default(),
            });
        }
        self.root.push(json::Animation {
            name: source.name.clone(),
            channels,
            samplers,
            extensions: None,
            extras: Default::default(),
        });
    }
}

fn rotations(keys: &[Keyframe]) -> impl Iterator<Item = f32> {
    // q and -q represent the same orientation. Keep successive samples on the same hemisphere.
    let mut previous = [0.; 4];
    keys.iter().flat_map(move |key| {
        let mut q = rotation(key.value).0;
        if q.iter().zip(previous).map(|(a, b)| a * b).sum::<f32>() < 0. {
            q = q.map(|v| -v);
        }
        previous = q;
        q
    })
}
