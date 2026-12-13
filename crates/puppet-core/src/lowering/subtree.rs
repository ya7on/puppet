//! Select a spatial root and named animations without consuming the analysis.
use std::{
    collections::{HashMap, HashSet},
    fmt,
};

use super::{Analysis, motion::Motion};
use crate::{Scene, classes::SPATIAL, ids::InstanceId};

/// A named selection that cannot form an independent scene.
#[derive(Debug, PartialEq, Eq)]
pub enum SubtreeError {
    UnknownSpatial(String),
    UnknownAnimation(String),
    DuplicateAnimation(String),
    OutsideSubtree { animation: String, target: String },
}

impl fmt::Display for SubtreeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownSpatial(name) => write!(f, "Unknown spatial node '{name}'"),
            Self::UnknownAnimation(name) => write!(f, "Unknown animation '{name}'"),
            Self::DuplicateAnimation(name) => write!(f, "Duplicate animation '{name}'"),
            Self::OutsideSubtree { animation, target } => {
                write!(
                    f,
                    "Animation '{animation}' targets '{target}' outside the selected subtree"
                )
            }
        }
    }
}

impl std::error::Error for SubtreeError {}

impl Analysis<'_> {
    /// Build an independent scene rooted at a named shape or Spatial.
    /// Its local transform is preserved. Pass an empty slice for a static scene.
    pub fn subtree(&self, root: &str, animations: &[&str]) -> Result<Scene, SubtreeError> {
        let tree = &self.tree;
        let root = tree
            .ids()
            .find(|&id| tree[id].name == Some(root) && tree.class(id).is_a(SPATIAL.name))
            .ok_or_else(|| SubtreeError::UnknownSpatial(root.to_owned()))?;
        let selected = self.select_animations(root, animations)?;
        Ok(self
            .lowering
            .lower(tree, &[root], selected)
            .expect("tree validated with this registry"))
    }

    fn select_animations(
        &self,
        root: InstanceId,
        animations: &[&str],
    ) -> Result<Vec<Motion>, SubtreeError> {
        let tree = &self.tree;
        if animations.is_empty() {
            return Ok(Vec::new());
        }
        let available: HashMap<_, _> = self
            .animations
            .iter()
            .filter_map(|clip| Some((tree[clip.id].name?, clip)))
            .collect();
        let inside = tree.subtree_ids(root);
        let mut seen = HashSet::new();
        let mut selected = Vec::with_capacity(animations.len());
        for &name in animations {
            let clip = available
                .get(name)
                .copied()
                .ok_or_else(|| SubtreeError::UnknownAnimation(name.to_owned()))?;
            if !seen.insert(clip.id) {
                return Err(SubtreeError::DuplicateAnimation(name.to_owned()));
            }
            if let Some(target) = clip.targets().find(|id| !inside.contains(&id.0)) {
                return Err(SubtreeError::OutsideSubtree {
                    animation: name.to_owned(),
                    target: tree[target].name.expect("explicit track target").to_owned(),
                });
            }
            selected.push(clip);
        }
        Ok(selected.into_iter().cloned().collect())
    }
}
