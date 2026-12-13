//! Translate the texture subset of the HIR into dense, document-local nodes.
use std::{collections::HashMap, sync::Arc};

use puppet_parser::{Diagnostic, DiagnosticCode};
use puppet_texture::{Graph, GraphError, Input, Node, Source, WhiteNoise};

use super::{InstanceId, Lowering, ObjectTree, Plan, integer};

pub(super) struct Sources {
    indices: HashMap<InstanceId, usize>,
    graph: Arc<Graph>,
}

impl Sources {
    pub(super) fn select(&self, id: InstanceId) -> Source {
        self.graph.source(self.indices[&id]).expect("texture input")
    }
}

pub(super) fn compile(lowering: &Lowering, tree: &ObjectTree) -> Result<Sources, Vec<Diagnostic>> {
    let plan = |id: InstanceId| lowering.plan(tree[id].class_id);
    let ids: Vec<_> = tree
        .ids()
        .filter(|&id| matches!(plan(id), Plan::WhiteNoise { .. } | Plan::Mix { .. }))
        .collect();
    let indices: HashMap<_, _> = ids
        .iter()
        .enumerate()
        .map(|(index, &id)| (id, index))
        .collect();
    let nodes = ids
        .iter()
        .map(|&id| {
            let input = |slot| indices[&tree.explicit(id, slot).inner.reference()];
            match *plan(id) {
                Plan::WhiteNoise { seed, scale } => Node::WhiteNoise(
                    WhiteNoise::new(integer(tree, id, seed), integer(tree, id, scale))
                        .expect("validated scale"),
                ),
                Plan::Mix { a, b, factor } => Node::Mix {
                    a: input(a),
                    b: input(b),
                    factor: tree.properties(id)[factor]
                        .expect("default factor")
                        .value()
                        .float(),
                },
                _ => unreachable!("texture node"),
            }
        })
        .collect();
    let graph =
        Graph::new(nodes).map_err(|error| vec![cycle_error(error, tree, lowering, &ids)])?;
    Ok(Sources { indices, graph })
}

fn cycle_error(
    error: GraphError,
    tree: &ObjectTree,
    lowering: &Lowering,
    ids: &[InstanceId],
) -> Diagnostic {
    let GraphError::Cycle { node, input } = error else {
        unreachable!("references and factors validated by the registry")
    };
    let id = ids[node];
    let Plan::Mix { a, b, .. } = *lowering.plan(tree[id].class_id) else {
        unreachable!("only Mix has inputs")
    };
    let slot = match input {
        Input::A => a,
        Input::B => b,
    };
    let reference = tree.explicit(id, slot);
    let target = tree[reference.inner.reference()].name.expect("named input");
    Diagnostic::new(
        DiagnosticCode::InvalidValue,
        reference.span,
        format!("Texture cycle through '{target}'"),
    )
    .with_label("this reference closes a cycle")
    .with_help("Choose an input that does not depend on this Mix.")
}
