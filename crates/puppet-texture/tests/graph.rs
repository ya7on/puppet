use puppet_texture::{Graph, GraphError, Input, Node, Size, WhiteNoise};

fn grain(seed: i64) -> Node {
    Node::WhiteNoise(WhiteNoise::new(seed, 2).unwrap())
}

#[test]
fn endpoints_and_midpoint_use_unrounded_samples() {
    for (factor, values) in [
        (0.0, [72, 23, 157, 50]),
        (0.25, [71, 64, 124, 91]),
        (0.5, [70, 105, 91, 132]),
        (1.0, [68, 187, 25, 214]),
    ] {
        let graph =
            Graph::new(vec![Node::Mix { a: 1, b: 2, factor }, grain(0), grain(-1)]).unwrap();
        let image = graph.source(0).unwrap().render(Size::new(2, 2).unwrap());
        let expected: Vec<_> = values.into_iter().flat_map(|v| [v; 3]).collect();
        assert_eq!(image.as_raw(), &expected, "factor {factor}");
    }
}

#[test]
fn invalid_inputs_and_factors_report_the_owner() {
    assert!(
        Graph::new(vec![]).unwrap().source(0).is_none(),
        "empty graph"
    );
    for factor in [-0.1, f32::INFINITY, f32::NAN, 1.1] {
        let error = Graph::new(vec![grain(1), Node::Mix { a: 0, b: 0, factor }]).unwrap_err();
        assert_eq!(
            error,
            GraphError::InvalidFactor { node: 1 },
            "factor {factor}"
        );
    }
    let missing = Graph::new(vec![
        Node::Mix {
            a: 1,
            b: 2,
            factor: 0.5,
        },
        grain(0),
    ])
    .unwrap_err();
    assert_eq!(
        missing,
        GraphError::MissingInput {
            node: 0,
            input: Input::B
        },
        "missing b"
    );
    let cycle = Graph::new(vec![
        grain(0),
        Node::Mix {
            a: 1,
            b: 0,
            factor: 1.0,
        },
    ])
    .unwrap_err();
    assert_eq!(
        cycle,
        GraphError::Cycle {
            node: 1,
            input: Input::A
        },
        "cycle at factor 1"
    );
}

#[test]
fn deep_shared_dependencies_do_not_require_recursion_or_repeated_evaluation() {
    let depth = 50_000;
    let mut nodes: Vec<_> = (1..=depth)
        .map(|next| Node::Mix {
            a: next,
            b: next,
            factor: 0.5,
        })
        .collect();
    nodes.push(grain(-1));
    let graph = Graph::new(nodes).unwrap();
    let first = graph.source(0).unwrap();
    let leaf = graph.source(depth).unwrap();
    drop(graph);
    let size = Size::new(2, 2).unwrap();
    assert_eq!(first.render(size), leaf.render(size));
}
