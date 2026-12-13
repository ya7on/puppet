//! Validate all nodes once and evaluate only the selected dependencies per pixel.
use std::sync::Arc;

use super::{RgbImage, Size, WhiteNoise};

#[derive(Debug, Clone, Copy)]
pub enum Node {
    Black,
    WhiteNoise(WhiteNoise),
    Mix { a: usize, b: usize, factor: f32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Input {
    A,
    B,
}

#[derive(Debug, PartialEq, Eq)]
pub enum GraphError {
    InvalidFactor { node: usize },
    MissingInput { node: usize, input: Input },
    Cycle { node: usize, input: Input },
}

/// A graph whose node indices follow the caller's declaration order.
#[derive(Debug)]
pub struct Graph {
    nodes: Vec<Node>,
    order: Vec<usize>,
}

impl Graph {
    /// Check all references and factors, including unreachable branches.
    pub fn new(nodes: Vec<Node>) -> Result<Arc<Self>, GraphError> {
        let order = dependency_order(&nodes)?;
        Ok(Arc::new(Self { nodes, order }))
    }

    /// Select a root without allocating a raster or copying its dependencies.
    pub fn source(self: &Arc<Self>, root: usize) -> Option<Source> {
        self.nodes.get(root)?;
        Some(Source {
            graph: self.clone(),
            root,
        })
    }

    fn reachable(&self, root: usize) -> Vec<usize> {
        let mut needed = vec![false; self.nodes.len()];
        needed[root] = true;
        let mut selected = Vec::new();
        for &id in self.order.iter().rev() {
            if needed[id] {
                selected.push(id);
                if let Node::Mix { a, b, .. } = self.nodes[id] {
                    needed[a] = true;
                    needed[b] = true;
                }
            }
        }
        selected.reverse();
        selected
    }
}

pub struct Source {
    graph: Arc<Graph>,
    root: usize,
}

impl Source {
    pub fn render(&self, size: Size) -> RgbImage {
        let order = self.graph.reachable(self.root);
        let mut samples = vec![[0.0; 3]; self.graph.nodes.len()];
        size.rasterize(|pixel| {
            for &id in &order {
                samples[id] = match self.graph.nodes[id] {
                    Node::Black => [0.0; 3],
                    Node::WhiteNoise(noise) => noise.sample(pixel),
                    Node::Mix { a, b, factor } => std::array::from_fn(|channel| {
                        samples[a][channel] * (1.0 - factor) + samples[b][channel] * factor
                    }),
                };
            }
            samples[self.root]
        })
    }
}

#[derive(Clone, Copy, PartialEq)]
enum State {
    New,
    Visiting,
    Done,
}

// Each frame resumes at the next input. A reference to a visiting node
// closes a cycle, while a completed node can be shared by any other branch.
fn dependency_order(nodes: &[Node]) -> Result<Vec<usize>, GraphError> {
    let mut states = vec![State::New; nodes.len()];
    let mut order = Vec::with_capacity(nodes.len());
    let mut stack = Vec::new();
    for start in 0..nodes.len() {
        if states[start] == State::Done {
            continue;
        }
        stack.push((start, Some(Input::A)));
        while let Some((node, port)) = stack.pop() {
            states[node] = State::Visiting;
            if let (Node::Mix { a, b, factor }, Some(input)) = (nodes[node], port) {
                if !(0.0..=1.0).contains(&factor) {
                    return Err(GraphError::InvalidFactor { node });
                }
                let (child, next) = match input {
                    Input::A => (a, Some(Input::B)),
                    Input::B => (b, None),
                };
                stack.push((node, next));
                match states.get(child) {
                    None => return Err(GraphError::MissingInput { node, input }),
                    Some(State::Visiting) => return Err(GraphError::Cycle { node, input }),
                    Some(State::New) => stack.push((child, Some(Input::A))),
                    Some(State::Done) => {}
                }
            } else {
                states[node] = State::Done;
                order.push(node);
            }
        }
    }
    Ok(order)
}
