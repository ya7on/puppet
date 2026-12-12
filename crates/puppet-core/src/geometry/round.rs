//! A sphere is a capsule whose two hemispheres share an equator.
use std::f64::consts::FRAC_PI_2;

use puppet_parser::{Diagnostic, DiagnosticCode, span::Span};

use super::{half_extent, ring_survives};

pub(crate) struct Ring {
    pub radius: f32,
    pub y: f32,
    pub normal_radius: f32,
    pub normal_y: f32,
}

/// From the equator up to, but excluding, the pole. A quarter turn
/// takes roughly a quarter of the segments around the circumference.
pub(crate) fn hemisphere(
    radius: f32,
    half: f32,
    segments: u32,
) -> impl DoubleEndedIterator<Item = Ring> + ExactSizeIterator {
    let bands = segments.div_ceil(4);
    let offset = f64::from(half) - f64::from(radius);
    (0..bands).map(move |i| {
        let angle = FRAC_PI_2 * f64::from(i) / f64::from(bands);
        let (sin, cos) = angle.sin_cos();
        Ring {
            radius: (f64::from(radius) * cos) as f32,
            y: (offset + f64::from(radius) * sin) as f32,
            normal_radius: cos as f32,
            normal_y: sin as f32,
        }
    })
}

pub(super) fn validate(
    (radius, span): (f32, Span),
    height: Option<(f32, Span)>,
    segments: Option<u32>,
    errors: &mut Vec<Diagnostic>,
) {
    if let Some((height, target)) = height
        && height < 2. * radius
    {
        errors.push(
            Diagnostic::new(
                DiagnosticCode::InvalidValue,
                target,
                "Capsule 'height' must be at least twice 'radius'",
            )
            .with_label("height includes both hemispheres")
            .with_related(span, "radius of each hemisphere")
            .with_help("Increase 'height' or reduce 'radius'."),
        );
        return;
    }
    let Some(segments) = segments else { return };
    let half = height.map_or(radius, |(h, _)| half_extent(h));
    let mut above = half;
    for ring in hemisphere(radius, half, segments).rev() {
        if ring.y >= above
            || (ring.radius < f32::MIN_POSITIVE && !ring_survives(ring.radius, segments))
        {
            errors.push(
                Diagnostic::new(
                    DiagnosticCode::InvalidValue,
                    span,
                    "Radius too small for this shape and segment count",
                )
                .with_label("rounding collapses rings or sectors")
                .with_help("Increase the radius relative to the height or reduce 'segments'."),
            );
            break;
        }
        above = ring.y;
    }
}
