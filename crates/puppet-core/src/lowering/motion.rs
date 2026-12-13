//! Check explicit animation membership after every object has been defined.
mod track;

use super::{Lowering, Plan};
use crate::{
    Animation, Channel, Keyframe, Node, NodeId, Primitive, TransformProperty,
    animation::{self, Axis, SamplingError},
    hir::ObjectTree,
    ids::InstanceId,
    types::Value,
};
use puppet_parser::{
    Diagnostic, DiagnosticCode,
    span::{Span, Spanned},
};
use std::collections::HashMap;
use track::Track;

fn invalid(span: Span, message: impl Into<String>) -> Diagnostic {
    Diagnostic::new(DiagnosticCode::InvalidValue, span, message)
        .with_label("invalid animation data")
}

fn sampling_error(span: Span, error: SamplingError) -> Diagnostic {
    match error {
        SamplingError::TimePrecision => {
            invalid(span, "Animation keys are too close for intermediate times")
                .with_help("Spread the key times farther apart.")
        }
        SamplingError::RotationLimit(limit) => invalid(
            span,
            format!("Rotation interval needs more than {limit} steps"),
        )
        .with_help("Split the turn across more rotation keys."),
    }
}

#[derive(Clone)]
pub(super) struct Motion {
    pub(super) id: InstanceId,
    channels: Vec<Pending>,
}

// Spatial node IDs and local defaults become available during scene construction.
#[derive(Clone)]
struct Pending {
    target: InstanceId,
    property: TransformProperty,
    animated: [bool; 3],
    keys: Vec<Keyframe>,
}

impl Motion {
    pub(super) fn targets(&self) -> impl Iterator<Item = InstanceId> + '_ {
        self.channels.iter().map(|channel| channel.target)
    }

    pub(super) fn bind(
        self,
        tree: &ObjectTree,
        targets: &[Option<NodeId>],
        nodes: &[Node<Primitive>],
    ) -> Animation {
        let channels = self
            .channels
            .into_iter()
            .map(|mut channel| {
                let target = targets[channel.target.0].expect("validated spatial target");
                let transform = nodes[target.index()].transform;
                let base = match channel.property {
                    TransformProperty::Position => transform.position,
                    TransformProperty::Rotation => transform.rotation,
                    TransformProperty::Scale => transform.scale,
                };
                for (axis, value) in base.into_iter().enumerate() {
                    if !channel.animated[axis] {
                        for key in &mut channel.keys {
                            key.value[axis] = f64::from(value);
                        }
                    }
                }
                Channel {
                    target,
                    property: channel.property,
                    keys: channel.keys,
                }
            })
            .collect();
        Animation {
            name: tree[self.id].name.map(str::to_owned),
            channels,
        }
    }
}

pub(super) fn compile(
    lowering: &Lowering,
    tree: &ObjectTree,
    mut output: Option<&mut Vec<Motion>>,
) -> Result<(), Vec<Diagnostic>> {
    let mut tracks = HashMap::new();
    let mut animations = Vec::new();
    let mut errors = Vec::new();
    for id in tree.ids() {
        match *lowering.plan(tree[id].class_id) {
            Plan::Track {
                target,
                parameter,
                keys,
            } => {
                let target = tree.explicit(id, target).inner.reference();
                match track::read(
                    tree,
                    target,
                    tree.explicit(id, parameter),
                    tree.explicit(id, keys),
                ) {
                    Ok(track) => {
                        tracks.insert(id, track);
                    }
                    Err(error) => errors.push(*error),
                }
            }
            Plan::Animation { tracks } => animations.push((id, tree.explicit(id, tracks))),
            _ => {}
        }
    }
    for (id, list) in animations {
        let groups = group(tree, list, &tracks, &mut errors);
        let mut channels = output.as_ref().map(|_| Vec::with_capacity(groups.len()));
        for group in groups {
            if let Err(error) = group.sample(channels.as_mut()) {
                errors.push(sampling_error(list.span, error));
            }
        }
        if let (Some(motions), Some(channels)) = (&mut output, channels) {
            motions.push(Motion { id, channels });
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

struct Group<'a> {
    target: InstanceId,
    property: TransformProperty,
    axes: [Option<(&'a Axis, Span)>; 3],
}

impl Group<'_> {
    fn sample(self, channels: Option<&mut Vec<Pending>>) -> Result<(), SamplingError> {
        let axes = self.axes.map(|slot| slot.map(|(keys, _)| keys));
        let Some(channels) = channels else {
            return animation::combine(axes, self.property, |_| {});
        };
        let mut keys = Vec::new();
        animation::combine(axes, self.property, |key| keys.push(key))?;
        channels.push(Pending {
            target: self.target,
            property: self.property,
            animated: axes.map(|a| a.is_some()),
            keys,
        });
        Ok(())
    }
}

fn group<'a>(
    tree: &ObjectTree,
    list: Spanned<Value>,
    tracks: &'a HashMap<InstanceId, Track>,
    errors: &mut Vec<Diagnostic>,
) -> Vec<Group<'a>> {
    let references = tree.elements(list.inner);
    if references.is_empty() {
        errors.push(
            invalid(list.span, "Empty track list").with_help("List at least one named Track."),
        );
    }
    let mut groups = Vec::new();
    let mut indices = HashMap::new();
    for item in references {
        let Some(track) = tracks.get(&item.inner.reference()) else {
            continue;
        };
        let index = *indices
            .entry((track.target, track.property))
            .or_insert_with(|| {
                groups.push(Group {
                    target: track.target,
                    property: track.property,
                    axes: [None; 3],
                });
                groups.len() - 1
            });
        let slot = &mut groups[index].axes[track.axis];
        if let Some((_, first)) = slot {
            errors.push(
                invalid(
                    item.span,
                    "Conflicting tracks for the same object and property",
                )
                .with_related(*first, "first track for this component")
                .with_help("Use one track per component in each animation."),
            );
        } else {
            *slot = Some((&track.keys, item.span));
        }
    }
    groups
}
