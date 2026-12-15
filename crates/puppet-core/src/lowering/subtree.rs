//! Select a spatial root and named animations without consuming the analysis.
use std::collections::{HashMap, HashSet};

use super::{Analysis, motion::Motion};
use crate::{Scene, classes::SPATIAL, hir::ObjectTree, ids::InstanceId};

/// A named selection that cannot form an independent scene.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum SubtreeError {
    #[error("Unknown spatial node '{0}'")]
    UnknownSpatial(String),
    #[error("Unknown animation '{0}'")]
    UnknownAnimation(String),
    #[error("Duplicate animation '{0}'")]
    DuplicateAnimation(String),
    #[error("Animation '{animation}' targets '{target}' outside the selected subtree")]
    OutsideSubtree { animation: String, target: String },
}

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
    inside: std::ops::RangeInclusive<InstanceId>,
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
        if let Some(target) = targets.find(|id| !self.inside.contains(id)) {
            return Err(SubtreeError::OutsideSubtree {
                animation: name(),
                target: tree[target].name.expect("explicit track target").to_owned(),
            });
        }
        Ok(())
    }
}
