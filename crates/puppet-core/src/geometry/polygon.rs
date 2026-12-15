//! A simple contour in local XZ. Predicates use the rounded mesh coordinates.
use std::collections::HashSet;

use glam::Vec2;
use puppet_parser::{
    Diagnostic, DiagnosticCode,
    span::{Span, Spanned},
};
use robust::{Coord, orient2d};
use rstar::{
    RTree, RTreeObject,
    primitives::{GeomWithData, Line},
};
use spade::{ConstrainedDelaunayTriangulation, Point2, RefinementParameters, Triangulation};

use crate::{hir::ObjectTree, types::Value};

pub(crate) fn points(tree: &ObjectTree, value: Value) -> Result<Vec<Vec2>, Span> {
    tree.elements(value)
        .iter()
        .map(|row| {
            let [x, z] = tree.elements(row.inner) else {
                return Err(row.span);
            };
            Ok(Vec2::new(x.inner.float(), z.inner.float()))
        })
        .collect()
}

pub(super) fn validate(tree: &ObjectTree, input: Spanned<Value>) -> Option<Diagnostic> {
    let invalid = |span, label| {
        Diagnostic::new(
            DiagnosticCode::InvalidValue,
            span,
            "Invalid polygon contour",
        )
        .with_label(label)
        .with_help("Trace one simple outline with distinct [x, z] pairs. Omit the closing point.")
    };
    let points = match points(tree, input.inner) {
        Ok(points) => points,
        Err(span) => return Some(invalid(span, "expected exactly two coordinates [x, z]")),
    };
    if points.len() < 3 {
        return Some(invalid(input.span, "expected at least three points"));
    }
    let rows = tree.elements(input.inner);
    let n = points.len();
    for i in 0..n {
        let a = points[(i + n - 1) % n];
        let b = points[i];
        let c = points[(i + 1) % n];
        if b == c {
            return Some(invalid(
                rows[(i + 1).min(n - 1)].span,
                "consecutive points coincide",
            ));
        }
        if turn(a, b, c) == 0. && !between(a, b, c) {
            return Some(invalid(rows[i].span, "adjacent edges overlap"));
        }
    }
    let (i, j) = intersecting_edges(&points)?;
    Some(
        invalid(rows[j].span, "edge starting here intersects another edge")
            .with_related(rows[i].span, "other edge starts here"),
    )
}

fn intersecting_edges(points: &[Vec2]) -> Option<(usize, usize)> {
    let n = points.len();
    // Widen before computing envelope extents for opposite f32 extremes.
    let edge = |i: usize| {
        Line::new(
            points[i].as_dvec2().to_array(),
            points[(i + 1) % n].as_dvec2().to_array(),
        )
    };
    let tree = RTree::bulk_load((0..n).map(|i| GeomWithData::new(edge(i), i)).collect());
    // Preserve the first intersecting pair in declaration order, independent of tree traversal.
    for i in 0..n - 2 {
        let end = if i == 0 { n - 1 } else { n };
        let other = tree
            .locate_in_envelope_intersecting(edge(i).envelope())
            .map(|candidate| candidate.data)
            .filter(|&j| {
                (i + 2..end).contains(&j)
                    && intersects(points[i], points[i + 1], points[j], points[(j + 1) % n])
            })
            .min();
        if let Some(j) = other {
            return Some((i, j));
        }
    }
    None
}

fn between(a: Vec2, b: Vec2, c: Vec2) -> bool {
    b.cmpge(a.min(c)).all() && b.cmple(a.max(c)).all()
}

fn intersects(a: Vec2, b: Vec2, c: Vec2, d: Vec2) -> bool {
    fn straddles(a: Vec2, b: Vec2, c: Vec2, d: Vec2) -> bool {
        let first = turn(a, b, c);
        let second = turn(a, b, d);
        (first == 0. && between(a, c, b))
            || (second == 0. && between(a, d, b))
            || first * second < 0.
    }
    straddles(a, b, c, d) && straddles(c, d, a, b)
}

// Adaptive orientation avoids cancellation when coordinates have very different scales.
fn turn(a: Vec2, b: Vec2, c: Vec2) -> f64 {
    let coord = |Vec2 { x, y }| Coord { x, y };
    orient2d(coord(a), coord(b), coord(c))
}

/// At the leftmost, then backmost point of a simple contour the corner is convex.
pub(crate) fn orient(points: &mut [Vec2]) {
    let n = points.len();
    let i = (0..n)
        .min_by(|&a, &b| {
            points[a]
                .to_array()
                .partial_cmp(&points[b].to_array())
                .unwrap()
        })
        .unwrap();
    if turn(points[(i + n - 1) % n], points[i], points[(i + 1) % n]) < 0. {
        points[1..].reverse();
    }
}

/// Triangulate a validated, positively wound XZ contour. Every boundary edge
/// must also be an edge of the cap, including collinear runs along the rim.
pub(crate) fn triangulate(points: &[Vec2]) -> Vec<[u32; 3]> {
    let n = points.len();
    // Map the smallest nonzero f32 (2^-149) to Spade's minimum (2^-142).
    // Scaling by a power of two in f64 is exact. Only indices leave this function.
    let vertices = points
        .iter()
        .map(|p| {
            let p = p.as_dvec2() * 128.;
            Point2::new(p.x, p.y)
        })
        .collect();
    let edges = (0..n).map(|i| [i, (i + 1) % n]).collect();
    let mut mesh = ConstrainedDelaunayTriangulation::<Point2<f64>>::bulk_load_cdt(vertices, edges)
        .expect("scaled finite f32 coordinates are within Spade's range");

    // Request the outside-face classification without adding Steiner vertices.
    // We need only excluded_faces, which is independent of refinement completion.
    let params = RefinementParameters::new()
        .exclude_outer_faces(true)
        .with_max_additional_vertices(0);
    let outside: HashSet<_> = mesh.refine(params).excluded_faces.into_iter().collect();
    mesh.inner_faces()
        .filter(|face| !outside.contains(&face.fix()))
        .map(|face| face.vertices().map(|v| v.index() as u32))
        .collect()
}
