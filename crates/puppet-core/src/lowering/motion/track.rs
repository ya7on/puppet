//! Resolve a Track independently of which animations reference it.
use super::invalid;
use crate::{
    TransformProperty,
    animation::{Axis, AxisKey, Interpolation},
    classes::{POSITION, ROTATION, SCALE, SPATIAL},
    hir::ObjectTree,
    ids::InstanceId,
    parameter::Parameter,
    types::Value,
};
use puppet_parser::{
    Diagnostic,
    span::{Span, Spanned},
};

pub(super) struct Track {
    pub target: InstanceId,
    pub property: TransformProperty,
    pub axis: usize,
    pub keys: Axis,
}

pub(super) fn read(
    tree: &ObjectTree,
    target: InstanceId,
    name: Spanned<Value>,
    keys: Spanned<Value>,
) -> Result<Track, Box<Diagnostic>> {
    let class = &tree.registry().classes()[tree[target].class_id.0];
    let parameter = tree.string(name.inner);
    let Some(slot) = class.slot(parameter) else {
        return Err(Box::new(
            invalid(
                name.span,
                format!("Unknown property '{}' on {}", parameter, class.name),
            )
            .with_related(
                tree[target].declaration,
                format!("{} declared here", class.name),
            )
            .with_help("Use the exact name of a position, rotation or scale component."),
        ));
    };
    let Some((property, axis)) = component(parameter).filter(|_| class.is_a(SPATIAL.name)) else {
        return Err(Box::new(
            invalid(
                name.span,
                format!("Cannot animate '{}.{}'", class.name, parameter),
            )
            .with_help("Only position, rotation and scale components can be animated."),
        ));
    };
    let keys = read_keys(tree, keys, &class.parameters[slot])?;
    Ok(Track {
        target,
        property,
        axis,
        keys,
    })
}

fn component(name: &str) -> Option<(TransformProperty, usize)> {
    [
        (TransformProperty::Position, POSITION),
        (TransformProperty::Rotation, ROTATION),
        (TransformProperty::Scale, SCALE),
    ]
    .into_iter()
    .find_map(|(property, params)| {
        params
            .iter()
            .position(|p| p.name == name)
            .map(|axis| (property, axis))
    })
}

fn number(input: &Spanned<Value>, name: &str) -> Result<f32, Box<Diagnostic>> {
    match input.inner {
        Value::Int(n) => Ok(n as f32),
        Value::Float(n) => Ok(n),
        _ => Err(Box::new(
            invalid(input.span, format!("Expected a number for '{name}'"))
                .with_help("Use a Float or an integer literal."),
        )),
    }
}

fn read_keys(
    tree: &ObjectTree,
    input: Spanned<Value>,
    parameter: &Parameter,
) -> Result<Axis, Box<Diagnostic>> {
    let items = tree.elements(input.inner);
    if items.is_empty() {
        return Err(Box::new(
            invalid(input.span, "Empty key list")
                .with_help("Supply at least one [time value] key."),
        ));
    }
    let mut keys = Vec::with_capacity(items.len());
    let mut previous: Option<(f32, Span)> = None;
    for (index, item) in items.iter().enumerate() {
        let (time, value, outgoing) = match tree.elements(item.inner) {
            [time, value] => (time, value, Interpolation::Linear),
            [_, _, mode] if index + 1 == items.len() => {
                return Err(Box::new(
                    invalid(mode.span, "Interpolation on the last key")
                        .with_help("Remove the mode. The last key has no outgoing interval."),
                ));
            }
            [time, value, mode] => (time, value, interpolation(tree, mode)?),
            _ => {
                return Err(Box::new(
                    invalid(
                        item.span,
                        "Expected a time and value pair with an optional mode",
                    )
                    .with_help(r#"Write [time value] or [time value "mode"]."#),
                ));
            }
        };
        let seconds = key_time(time, previous)?;
        let sample = number(value, parameter.name)?;
        if let Some(rule) = parameter.violation(Value::Float(sample)) {
            return Err(Box::new(rule.diagnostic(parameter.name, value.span)));
        }
        keys.push(AxisKey {
            time: seconds,
            value: sample,
            outgoing,
        });
        previous = Some((seconds, time.span));
    }
    Ok(keys)
}

fn interpolation(
    tree: &ObjectTree,
    name: &Spanned<Value>,
) -> Result<Interpolation, Box<Diagnostic>> {
    let Value::String(_) = name.inner else {
        return Err(Box::new(
            invalid(name.span, "Expected an interpolation string")
                .with_help("Quote the mode, for example \"ease_in\"."),
        ));
    };
    match tree.string(name.inner) {
        "linear" => Ok(Interpolation::Linear),
        "ease_in" => Ok(Interpolation::EaseIn),
        "ease_out" => Ok(Interpolation::EaseOut),
        "ease_in_out" => Ok(Interpolation::EaseInOut),
        mode => Err(Box::new(
            invalid(name.span, format!("Unknown interpolation '{mode}'"))
                .with_help("Use \"linear\", \"ease_in\", \"ease_out\" or \"ease_in_out\"."),
        )),
    }
}

fn key_time(time: &Spanned<Value>, previous: Option<(f32, Span)>) -> Result<f32, Box<Diagnostic>> {
    let seconds = number(time, "time")?;
    if seconds < 0. {
        return Err(Box::new(
            invalid(time.span, "Negative key time")
                .with_help("Use seconds starting at zero or later."),
        ));
    }
    if let Some((last, span)) = previous
        && seconds <= last
    {
        return Err(Box::new(
            invalid(
                time.span,
                "Key times must strictly increase after Float conversion",
            )
            .with_related(span, "previous time")
            .with_help("Order keys by time and separate equal or rounded timestamps."),
        ));
    }
    Ok(seconds)
}
