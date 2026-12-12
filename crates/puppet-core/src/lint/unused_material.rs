use std::collections::HashSet;

use crate::{classes::MATERIAL, hir::ObjectTree, types::Value};
use puppet_parser::{Diagnostic, DiagnosticCode};

pub(super) fn check(tree: &ObjectTree, warnings: &mut Vec<Diagnostic>) {
    let referenced: HashSet<_> = tree
        .arguments()
        .filter_map(|argument| match argument.value() {
            Value::Ref(target) => Some(target),
            _ => None,
        })
        .collect();

    for &id in &tree.roots {
        let instance = &tree[id];
        let class = &tree.registry().classes()[instance.class_id.0];
        if !class.is_a(MATERIAL.name) || referenced.contains(&id) {
            continue;
        }

        let code = DiagnosticCode::UnusedMaterial;
        let span = instance.declaration;
        let warning = match instance.name {
            Some(name) => Diagnostic::new(code, span, format!("Unused material `{name}`"))
                .with_label("no shape references this material")
                .with_help(format!(
                    "Set `material: {name}` on a shape or remove this declaration."
                )),
            None => Diagnostic::new(code, span, "Unused anonymous material")
                .with_label("a material needs a name to be referenced")
                .with_help(
                    "Name this material and reference it from a shape or remove this declaration.",
                ),
        };
        warnings.push(warning);
    }
}
