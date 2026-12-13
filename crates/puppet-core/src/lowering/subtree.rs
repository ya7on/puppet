//! Select a spatial root and named animations without consuming the analysis.
use std::{
    collections::{HashMap, HashSet},
    fmt,
};

use super::{Analysis, motion::Motion};
use crate::{Scene, classes::SPATIAL, hir::ObjectTree, ids::InstanceId};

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
        let mut selection = Selection::new(tree, root);
        let mut selected = Vec::with_capacity(animations.len());
        for &name in animations {
            let clip = available
                .get(name)
                .copied()
                .ok_or_else(|| SubtreeError::UnknownAnimation(name.to_owned()))?;
            selection.include(tree, clip.id, clip.targets())?;
            selected.push(clip);
        }
        Ok(selected.into_iter().cloned().collect())
    }
}

/// Both named library selections and Model references use this membership check.
pub(super) struct Selection {
    inside: std::ops::Range<usize>,
    seen: HashSet<InstanceId>,
}

impl Selection {
    pub(super) fn new(tree: &ObjectTree, root: InstanceId) -> Self {
        Self {
            inside: tree.subtree_ids(root),
            seen: HashSet::new(),
        }
    }

    pub(super) fn include(
        &mut self,
        tree: &ObjectTree,
        clip: InstanceId,
        mut targets: impl Iterator<Item = InstanceId>,
    ) -> Result<(), SubtreeError> {
        let name = || tree[clip].name.expect("named animation").to_owned();
        if !self.seen.insert(clip) {
            return Err(SubtreeError::DuplicateAnimation(name()));
        }
        if let Some(target) = targets.find(|id| !self.inside.contains(&id.0)) {
            return Err(SubtreeError::OutsideSubtree {
                animation: name(),
                target: tree[target].name.expect("explicit track target").to_owned(),
            });
        }
        Ok(())
    }
}
