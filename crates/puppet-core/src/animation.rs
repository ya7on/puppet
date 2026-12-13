//! Local transform channels with a shared time grid for all three axes.
use crate::NodeId;

#[derive(Debug, PartialEq)]
pub struct Animation {
    pub name: Option<String>,
    pub channels: Vec<Channel>,
}

#[derive(Debug, PartialEq)]
pub struct Channel {
    pub target: NodeId,
    pub property: TransformProperty,
    /// Nonempty and strictly increasing in seconds.
    pub keys: Vec<Keyframe>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TransformProperty {
    Position,
    Rotation,
    Scale,
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Keyframe {
    pub time: f32,
    /// Local XYZ components, in meters, intrinsic YXZ degrees or scale factors.
    /// Double precision preserves small increments on top of large initial angles.
    pub value: [f64; 3],
}

pub(crate) type Axis = Vec<(f32, f32)>;

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    // Preserve a constant component even at the largest Float magnitudes.
    if a == b { a } else { a * (1. - t) + b * t }
}

fn at(keys: &Axis, time: f32) -> f64 {
    let i = keys.partition_point(|&(t, _)| t < time);
    if i == keys.len() {
        return f64::from(keys[i - 1].1);
    }
    let (end, b) = keys[i];
    if i == 0 || end == time {
        return f64::from(b);
    }
    let (start, a) = keys[i - 1];
    let t = (f64::from(time) - f64::from(start)) / (f64::from(end) - f64::from(start));
    lerp(f64::from(a), f64::from(b), t)
}

pub(crate) fn combine(
    axes: [Option<&Axis>; 3],
    property: TransformProperty,
) -> Result<Vec<Keyframe>, &'static str> {
    let mut times: Vec<_> = axes
        .iter()
        .flatten()
        .flat_map(|axis| axis.iter().map(|k| k.0))
        .collect();
    times.sort_unstable_by(f32::total_cmp);
    times.dedup();
    let mut keys = Vec::with_capacity(times.len());
    for time in times {
        let key = Keyframe {
            time,
            value: axes.map(|axis| axis.map_or(0., |keys| at(keys, time))),
        };
        if property == TransformProperty::Rotation
            && let Some(&prev) = keys.last()
        {
            subdivide(&mut keys, prev, key)?;
        }
        keys.push(key);
    }
    Ok(keys)
}

// Quaternion interpolation takes the shortest arc. Split long turns, and
// approximate simultaneous Euler motion with a finer angular step.
fn subdivide(keys: &mut Vec<Keyframe>, a: Keyframe, b: Keyframe) -> Result<(), &'static str> {
    const SINGLE_AXIS_STEP: f64 = 120.;
    const COMPOUND_STEP: f64 = 4.;
    const MAX_STEPS: usize = 4096;
    let changes: [f64; 3] = std::array::from_fn(|i| (b.value[i] - a.value[i]).abs());
    let compound = changes.iter().filter(|&&d| d > 0.).count() > 1;
    let limit = if compound {
        COMPOUND_STEP
    } else {
        SINGLE_AXIS_STEP
    };
    let steps = (changes.iter().sum::<f64>() / limit).ceil() as usize;
    if steps > MAX_STEPS {
        return Err("Rotation interval needs more than 4096 steps");
    }
    let mut last = a.time;
    for i in 1..steps {
        let t = i as f64 / steps as f64;
        let time = lerp(f64::from(a.time), f64::from(b.time), t) as f32;
        if time <= last || time >= b.time {
            return Err("Rotation keys are too close for intermediate times");
        }
        let value = std::array::from_fn(|j| lerp(a.value[j], b.value[j], t));
        keys.push(Keyframe { time, value });
        last = time;
    }
    Ok(())
}
