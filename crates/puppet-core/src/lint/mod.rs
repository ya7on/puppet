//! Read-only checks on a fully validated document.
mod unused_material;

use crate::hir::ObjectTree;
use puppet_parser::Diagnostic;

type Rule = fn(&ObjectTree, &mut Vec<Diagnostic>);

const RULES: &[Rule] = &[unused_material::check];

pub(crate) fn run(tree: &ObjectTree) -> Vec<Diagnostic> {
    let mut warnings = Vec::new();
    for rule in RULES {
        rule(tree, &mut warnings);
    }
    warnings.sort_by_key(|warning| warning.span.start);
    warnings
}
