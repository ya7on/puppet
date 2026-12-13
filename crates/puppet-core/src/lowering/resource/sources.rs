//! Translate the texture subset of the HIR into dense, document-local nodes.
use std::{collections::HashMap, sync::Arc};

use puppet_parser::{Diagnostic, DiagnosticCode};
use puppet_texture::{Graph, GraphError, Input, Node, Source, WhiteNoise};

use super::{InstanceId, Lowering, ObjectTree, Plan, integer};
use crate::lowering::plan::SourcePlan;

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
    let sources: Vec<_> = tree
        .ids()
        .filter_map(|id| match lowering.plan(tree[id].class_id) {
            Plan::Source(plan) => Some((id, *plan)),
            _ => None,
        })
        .collect();
    let indices: HashMap<_, _> = sources
        .iter()
        .enumerate()
        .map(|(index, &(id, _))| (id, index))
        .collect();
    let nodes = sources
        .iter()
        .map(|&(id, plan)| {
            let input = |slot| indices[&tree.explicit(id, slot).inner.reference()];
            match plan {
                SourcePlan::Black => Node::Black,
                SourcePlan::WhiteNoise { seed, scale } => Node::WhiteNoise(
                    WhiteNoise::new(integer(tree, id, seed), integer(tree, id, scale))
                        .expect("validated scale"),
                ),
                SourcePlan::Blend { a, b, factor } => Node::Mix {
                    a: input(a),
                    b: input(b),
                    // Blend passes a through, but b still participates in cycle checks.
                    factor: factor.map_or(0.0, |slot| {
                        tree.properties(id)[slot]
                            .expect("default factor")
                            .value()
                            .float()
                    }),
                },
            }
        })
        .collect();
    let graph = Graph::new(nodes).map_err(|error| vec![cycle_error(error, tree, &sources)])?;
    Ok(Sources { indices, graph })
}

fn cycle_error(
    error: GraphError,
    tree: &ObjectTree,
    sources: &[(InstanceId, SourcePlan)],
) -> Diagnostic {
    let GraphError::Cycle { node, input } = error else {
        unreachable!("references and factors validated by the registry")
    };
    let (id, SourcePlan::Blend { a, b, .. }) = sources[node] else {
        unreachable!("only blends have inputs")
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
    .with_help("Choose an input that does not depend on this node.")
}
