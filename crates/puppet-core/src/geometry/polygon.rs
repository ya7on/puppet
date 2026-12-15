//! A simple contour in local XZ. Predicates use the rounded mesh coordinates.
use puppet_parser::{
    Diagnostic, DiagnosticCode,
    span::{Span, Spanned},
};
use robust::{Coord, orient2d};

use crate::{hir::ObjectTree, types::Value};

type Point = [f32; 2];

pub(crate) fn points(tree: &ObjectTree, value: Value) -> Result<Vec<Point>, Span> {
    tree.elements(value)
        .iter()
        .map(|row| {
            let [x, z] = tree.elements(row.inner) else {
                return Err(row.span);
            };
            Ok([x.inner.float(), z.inner.float()])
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

fn intersecting_edges(points: &[Point]) -> Option<(usize, usize)> {
    let n = points.len();
    for i in 0..n {
        for j in i + 2..n {
            let next = (j + 1) % n;
            if next != i && intersects(points[i], points[i + 1], points[j], points[next]) {
                return Some((i, j));
            }
        }
    }
    None
}

fn between(a: Point, b: Point, c: Point) -> bool {
    (0..2).all(|k| (a[k].min(c[k])..=a[k].max(c[k])).contains(&b[k]))
}

fn intersects(a: Point, b: Point, c: Point, d: Point) -> bool {
    fn straddles(a: Point, b: Point, c: Point, d: Point) -> bool {
        let first = turn(a, b, c);
        let second = turn(a, b, d);
        (first == 0. && between(a, c, b))
            || (second == 0. && between(a, d, b))
            || first * second < 0.
    }
    straddles(a, b, c, d) && straddles(c, d, a, b)
}

// Adaptive orientation avoids cancellation when coordinates have very different scales.
fn turn(a: Point, b: Point, c: Point) -> f64 {
    let coord = |[x, y]: Point| Coord { x, y };
    orient2d(coord(a), coord(b), coord(c))
}

/// At the leftmost, then backmost point of a simple contour the corner is convex.
pub(crate) fn orient(points: &mut [Point]) {
    let n = points.len();
    let i = (0..n)
        .min_by(|&a, &b| points[a].partial_cmp(&points[b]).unwrap())
        .unwrap();
    if turn(points[(i + n - 1) % n], points[i], points[(i + 1) % n]) < 0. {
        points[1..].reverse();
    }
}

/// Clip convex corners whose closed triangle contains no other remaining vertex.
/// Including the boundary keeps collinear points on the rim connected to both caps.
pub(crate) fn triangulate(points: &[Point]) -> Vec<[u32; 3]> {
    let mut ring: Vec<_> = (0..points.len()).collect();
    let mut triangles = Vec::with_capacity(points.len() - 2);
    while ring.len() >= 3 {
        let n = ring.len();
        let corner = |i| [ring[(i + n - 1) % n], ring[i], ring[(i + 1) % n]];
        let ear = (0..n)
            .find(|&i| is_ear(points, &ring, corner(i)))
            .expect("a simple polygon has an ear");
        triangles.push(corner(ear).map(|k| k as u32));
        ring.remove(ear);
    }
    triangles
}

fn is_ear(points: &[Point], ring: &[usize], corner: [usize; 3]) -> bool {
    let [a, b, c] = corner.map(|k| points[k]);
    if turn(a, b, c) <= 0. {
        return false;
    }
    ring.iter().all(|&k| {
        let p = points[k];
        // A point outside the closed triangle lies to the right of at least one edge.
        corner.contains(&k) || turn(a, b, p) < 0. || turn(b, c, p) < 0. || turn(c, a, p) < 0.
    })
}
