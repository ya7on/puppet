//! Geometry checks and calculations shared with mesh generation.
use puppet_parser::{Diagnostic, DiagnosticCode, span::Span};

use crate::{
    constraints::{self, Constraint},
    hir::Argument,
    types::{Type, Value},
};

/// Resolved property slots shared by class validation and lowering.
pub(crate) enum Plan {
    Box {
        coordinates: [usize; 3],
        dimensions: [usize; 3],
    },
    Cylinder {
        coordinates: [usize; 3],
        radius_top: usize,
        radius_bottom: usize,
        height: usize,
        segments: usize,
    },
}

impl Plan {
    pub fn validate_argument(
        &self,
        slot: usize,
        name: &str,
        value: Value,
        span: Span,
    ) -> Option<Diagnostic> {
        let full_length = match self {
            Self::Box { dimensions, .. } => dimensions.contains(&slot),
            Self::Cylinder { height, .. } => *height == slot,
        };
        if full_length {
            return validate_dimension(name, value.float(), span);
        }
        None
    }

    pub fn validate_instance<'a>(
        &self,
        argument: impl Fn(usize) -> Option<Argument<'a>>,
    ) -> Option<Diagnostic> {
        let Self::Cylinder {
            radius_top,
            radius_bottom,
            segments,
            ..
        } = *self
        else {
            return None;
        };
        // Missing and invalid arguments already have their own diagnostics.
        let explicit = |slot| match argument(slot)? {
            Argument::Explicit { value, span } => Some((value.float(), *span)),
            Argument::Default(_) => unreachable!("radii are required"),
        };
        let (top, top_span) = explicit(radius_top)?;
        let (bottom, bottom_span) = explicit(radius_bottom)?;
        if top == 0. && bottom == 0. {
            return Some(
                Diagnostic::new(
                    DiagnosticCode::InvalidValue,
                    if top_span.start > bottom_span.start {
                        top_span
                    } else {
                        bottom_span
                    },
                    "'radius_top' and 'radius_bottom' cannot both be zero",
                )
                .with_label("both radii are zero")
                .with_help("Give at least one radius a positive value."),
            );
        }
        let count = segment_count(argument(segments)?.value());
        for (radius, span) in [(top, top_span), (bottom, bottom_span)] {
            if radius > 0. && radius < f32::MIN_POSITIVE && !ring_survives(radius, count) {
                return Some(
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
        None
    }
}

pub(crate) fn segment_count(value: Value) -> u32 {
    let Value::Int(count) = value else {
        unreachable!("expected an integer segment count")
    };
    u32::try_from(count).expect("bounded segment count")
}

/// Start at +X and preserve exact axis crossings even at very large radii.
pub(crate) fn ring_point(radius: f32, i: u32, segments: u32) -> [f32; 2] {
    let quarter = i * 4;
    let angle = std::f64::consts::FRAC_PI_2 * f64::from(quarter % segments) / f64::from(segments);
    let (sin, cos) = angle.sin_cos();
    let x = (f64::from(radius) * cos) as f32;
    let z = (f64::from(radius) * sin) as f32;
    match quarter / segments {
        0 => [x, z],
        1 => [-z, x],
        2 => [-x, -z],
        _ => [z, -x],
    }
}

// Subnormal radii can lose an entire sector when converted to mesh coordinates.
fn ring_survives(radius: f32, segments: u32) -> bool {
    let mut previous = [f64::from(radius), 0.];
    for i in 1..=segments {
        let next = ring_point(radius, i % segments, segments).map(f64::from);
        if previous[0] * next[1] <= previous[1] * next[0] {
            return false;
        }
        previous = next;
    }
    true
}

/// The mesh places opposite faces this far from the local origin.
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
