use puppet_parser::{Diagnostic, DiagnosticCode, span::Span};

use super::{Ring, ring_direction, ring_survives};

/// Start on the inside, pass under the tube and return over the top.
/// Include both copies of the inner ring for the UV seam.
pub(crate) fn profile(
    inner: f32,
    outer: f32,
    segments: u32,
) -> impl ExactSizeIterator<Item = Ring> {
    // Half the main resolution, rounded up to complete quadrants.
    let sides = 4 * segments.div_ceil(8);
    let tube = (f64::from(outer) - f64::from(inner)) * 0.5;
    (0..sides + 1).map(move |i| {
        let [normal_y, normal_radius] = ring_direction(i % sides, sides).as_vec2().to_array();
        // Offset from the inner wall to preserve small holes in large rings.
        Ring {
            radius: (f64::from(inner) + tube * (1. + f64::from(normal_radius))) as f32,
            y: (tube * f64::from(normal_y)) as f32,
            normal_radius,
            normal_y,
        }
    })
}

pub(super) fn validate(
    (inner, inner_span): (f32, Span),
    (outer, outer_span): (f32, Span),
    segments: Option<u32>,
) -> Option<Diagnostic> {
    if inner >= outer {
        return Some(
            Diagnostic::new(
                DiagnosticCode::InvalidValue,
                outer_span,
                "Torus 'radius_outer' must be greater than 'radius_inner'",
            )
            .with_label("outer edge of the ring")
            .with_related(inner_span, "inner edge of the ring")
            .with_help("Increase 'radius_outer' or reduce 'radius_inner'."),
        );
    }
    let segments = segments?;
    let mut previous = None;
    for ring in profile(inner, outer, segments) {
        if !ring_survives(ring.radius, segments)
            || previous.is_some_and(|(radius, y)| ring.radius == radius || ring.y == y)
        {
            return Some(
                Diagnostic::new(
                    DiagnosticCode::InvalidValue,
                    outer_span,
                    "Torus is too small or thin for this segment count",
                )
                .with_label("rounding collapses tube detail or ring sectors")
                .with_related(inner_span, "inner edge of the ring")
                .with_help("Enlarge the ring, thicken the tube or reduce 'segments'."),
            );
        }
        previous = Some((ring.radius, ring.y));
    }
    None
}
