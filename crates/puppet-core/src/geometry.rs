//! Geometry checks and calculations shared with mesh generation.
pub(crate) mod polygon;
pub(crate) mod round;
pub(crate) mod torus;

use glam::{DVec2, Vec2};
use puppet_parser::{
    Diagnostic, DiagnosticCode,
    span::{Span, Spanned},
};

use crate::{
    constraints::{self, Constraint},
    hir::{Argument, ObjectTree},
    types::{Type, Value},
};

/// Resolved property slots shared by class validation and lowering.
pub(crate) enum Plan {
    ExtrudedPolygon {
        points: usize,
        height: usize,
    },
    Box {
        dimensions: [usize; 3],
    },
    Prism {
        dimensions: [usize; 3],
        left_to_right: usize,
    },
    Plane {
        dimensions: [usize; 2],
    },
    Round {
        radius: usize,
        height: Option<usize>,
        segments: usize,
        smooth_faces: usize,
    },
    Torus {
        radius_inner: usize,
        radius_outer: usize,
        segments: usize,
        smooth_faces: usize,
    },
    Cylinder {
        radius_top: usize,
        radius_bottom: usize,
        height: usize,
        segments: usize,
        smooth_faces: usize,
    },
}

impl Plan {
    pub fn validate_argument(
        &self,
        slot: usize,
        name: &str,
        input: Spanned<Value>,
        tree: &ObjectTree,
    ) -> Option<Diagnostic> {
        let full_length = match self {
            Self::ExtrudedPolygon { points, height } => {
                if slot == *points {
                    return polygon::validate(tree, input);
                }
                slot == *height
            }
            Self::Box { dimensions } | Self::Prism { dimensions, .. } => dimensions.contains(&slot),
            Self::Plane { dimensions } => dimensions.contains(&slot),
            Self::Round { height, .. } => *height == Some(slot),
            Self::Torus { .. } => false,
            Self::Cylinder { height, .. } => *height == slot,
        };
        if full_length {
            return validate_dimension(name, input.inner.float(), input.span);
        }
        None
    }

    pub fn validate_instance<'a>(
        &self,
        argument: impl Fn(usize) -> Option<Argument<'a>>,
        errors: &mut Vec<Diagnostic>,
    ) {
        let dimension = |slot| match argument(slot) {
            Some(Argument::Explicit { value, span }) => Some((value.float(), *span)),
            Some(Argument::Default(_)) => unreachable!("dimensions are required"),
            None => None,
        };
        let count = |slot| argument(slot).map(|arg| segment_count(arg.value()));
        match *self {
            Self::Box { .. }
            | Self::Prism { .. }
            | Self::Plane { .. }
            | Self::ExtrudedPolygon { .. } => {}
            Self::Torus {
                radius_inner,
                radius_outer,
                segments,
                ..
            } => {
                if let (Some(inner), Some(outer)) =
                    (dimension(radius_inner), dimension(radius_outer))
                    && let Some(error) = torus::validate(inner, outer, count(segments))
                {
                    errors.push(error);
                }
            }
            Self::Cylinder {
                radius_top,
                radius_bottom,
                segments,
                ..
            } => validate_cylinder(
                [radius_top, radius_bottom].map(dimension),
                count(segments),
                errors,
            ),
            Self::Round {
                radius,
                height,
                segments,
                ..
            } => {
                if let Some(radius) = dimension(radius) {
                    round::validate(radius, height.and_then(dimension), count(segments), errors);
                }
            }
        }
    }
}

fn validate_cylinder(
    mut radii: [Option<(f32, Span)>; 2],
    segments: Option<u32>,
    errors: &mut Vec<Diagnostic>,
) {
    radii.sort_by_key(|radius| radius.map(|(_, span)| span.start));
    if let [Some((0., _)), Some((0., span))] = radii {
        errors.push(
            Diagnostic::new(
                DiagnosticCode::InvalidValue,
                span,
                "'radius_top' and 'radius_bottom' cannot both be zero",
            )
            .with_label("both radii are zero")
            .with_help("Give at least one radius a positive value."),
        );
    }

    // A ring depends on its own radius and the count, even if the
    // other radius is absent or invalid.
    let Some(count) = segments else {
        return;
    };
    for (radius, span) in radii.into_iter().flatten() {
        if radius > 0. && !ring_survives(radius, count) {
            errors.push(
                Diagnostic::new(
                    DiagnosticCode::InvalidValue,
                    span,
                    "Radius too small for this segment count",
                )
                .with_label("rounding collapses triangles on this ring")
                .with_help("Increase the radius or reduce 'segments'."),
            );
        }
    }
}

pub(crate) fn segment_count(value: Value) -> u32 {
    let Value::Int(count) = value else {
        unreachable!("expected an integer segment count")
    };
    u32::try_from(count).expect("bounded segment count")
}

pub(crate) struct Ring {
    pub radius: f32,
    pub y: f32,
    pub normal_radius: f32,
    pub normal_y: f32,
}

/// Sweep from the back (−Z) toward the left (−X). Evaluate one quadrant
/// at a time to preserve exact axis crossings even at very large radii.
pub(crate) fn ring_direction(i: u32, segments: u32) -> DVec2 {
    let quarter = i * 4;
    let angle = std::f64::consts::FRAC_PI_2 * f64::from(quarter % segments) / f64::from(segments);
    let [cos, sin] = DVec2::from_angle(angle).to_array();
    match quarter / segments {
        0 => DVec2::new(-sin, -cos),
        1 => DVec2::new(-cos, sin),
        2 => DVec2::new(sin, cos),
        _ => DVec2::new(cos, -sin),
    }
}

/// Round once, after scaling, for both sector validation and the mesh.
pub(crate) fn ring_point(direction: DVec2, radius: f32) -> Vec2 {
    (direction * f64::from(radius)).as_vec2()
}

// Subnormal radii can lose an entire sector when converted to mesh coordinates.
fn ring_survives(radius: f32, segments: u32) -> bool {
    if radius >= f32::MIN_POSITIVE {
        return true;
    }
    let point = |i| ring_point(ring_direction(i, segments), radius).as_dvec2();
    let mut previous = point(0);
    for i in 1..=segments {
        let next = point(i % segments);
        // The Y component of the 3D cross product is the reversed XZ determinant.
        if next.perp_dot(previous) <= 0. {
            return false;
        }
        previous = next;
    }
    true
}

/// Distance from the local origin to either end of a dimension.
pub(crate) fn half_extent(length: f32) -> f32 {
    length * 0.5
}

/// A dimension must exclude zero and allow at least one usable half-extent.
pub(crate) fn allows_extent(rules: &[Constraint]) -> bool {
    rules.iter().any(|rule| !rule.accepts(Value::Float(0.)))
        && constraints::maximum(Type::Float, rules).is_some_and(|max| half_extent(max.float()) > 0.)
}

fn validate_dimension(name: &str, length: f32, span: Span) -> Option<Diagnostic> {
    debug_assert!(length > 0.);
    (half_extent(length) == 0.).then(|| {
        Diagnostic::new(
            DiagnosticCode::InvalidValue,
            span,
            format!("'{name}' is too small to halve"),
        )
        .with_label("half of this dimension rounds to zero")
        .with_help("Increase this dimension or rescale the model.")
    })
}

#[cfg(test)]
mod tests {
    use super::{ring_direction, ring_point};

    #[test]
    fn quarter_turns_visit_back_left_front_right_exactly() {
        for r in [f32::from_bits(1), 1., f32::MAX] {
            let corners = [0, 1, 2, 3].map(|i| ring_point(ring_direction(i, 4), r).to_array());
            assert_eq!(
                corners,
                [[0., -r], [-r, 0.], [0., r], [r, 0.]],
                "XZ ring at radius {r}"
            );
        }
    }
}
