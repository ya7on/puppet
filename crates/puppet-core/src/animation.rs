//! Local transform channels with a shared time grid for all three axes.
use glam::DVec3;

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

pub(crate) type Axis = Vec<AxisKey>;

#[derive(Clone, Copy)]
pub(crate) struct AxisKey {
    pub time: f32,
    pub value: f32,
    pub outgoing: Interpolation,
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Interpolation {
    Linear,
    EaseIn,
    EaseOut,
    EaseInOut,
}

impl Interpolation {
    fn progress(self, t: f64) -> f64 {
        match self {
            Self::Linear => t,
            Self::EaseIn => t * t,
            Self::EaseOut => t * (2. - t),
            Self::EaseInOut if t < 0.5 => 2. * t * t,
            Self::EaseInOut => 1. - 2. * (1. - t).powi(2),
        }
    }
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    // Preserve a constant component even at the largest Float magnitudes.
    if a == b { a } else { a * (1. - t) + b * t }
}

fn at(keys: &Axis, time: f32) -> f64 {
    let i = keys.partition_point(|key| key.time < time);
    if i == keys.len() {
        return f64::from(keys[i - 1].value);
    }
    let b = keys[i];
    if i == 0 || b.time == time {
        return f64::from(b.value);
    }
    let a = keys[i - 1];
    let t = duration(a.time, time) / duration(a.time, b.time);
    lerp(
        f64::from(a.value),
        f64::from(b.value),
        a.outgoing.progress(t),
    )
}

fn duration(start: f32, end: f32) -> f64 {
    f64::from(end) - f64::from(start)
}

// A merged interval lies inside one original segment per axis. Limit each
// chord to 1/32 of that segment for at most 1/2048 normalized quadratic error.
fn easing_steps(keys: &Axis, start: f32, end: f32) -> usize {
    const STEPS_PER_CURVE: f64 = 32.;
    let i = keys.partition_point(|key| key.time <= start);
    if i == 0 || i == keys.len() {
        return 1;
    }
    let (a, b) = (keys[i - 1], keys[i]);
    if a.outgoing == Interpolation::Linear || a.value == b.value {
        return 1;
    }
    (STEPS_PER_CURVE * duration(start, end) / duration(a.time, b.time)).ceil() as usize
}

pub(crate) enum SamplingError {
    TimePrecision,
    RotationLimit(usize),
}

pub(crate) fn combine(
    axes: [Option<&Axis>; 3],
    property: TransformProperty,
    mut emit: impl FnMut(Keyframe),
) -> Result<(), SamplingError> {
    let mut times: Vec<_> = axes
        .iter()
        .flatten()
        .flat_map(|axis| axis.iter().map(|k| k.time))
        .collect();
    times.sort_unstable_by(f32::total_cmp);
    times.dedup();
    let first = sample(axes, times[0]);
    emit(first);
    let mut samples = Samples {
        last: first,
        steps: 0,
        emit,
    };
    for &interval in times.array_windows() {
        append_interval(&mut samples, axes, property, interval)?;
    }
    Ok(())
}

// Validation needs the preceding sample and step count even without an output buffer.
struct Samples<F> {
    last: Keyframe,
    steps: usize,
    emit: F,
}

impl<F: FnMut(Keyframe)> Samples<F> {
    fn push(&mut self, key: Keyframe) {
        self.last = key;
        self.steps += 1;
        (self.emit)(key);
    }
}

fn append_interval(
    samples: &mut Samples<impl FnMut(Keyframe)>,
    axes: [Option<&Axis>; 3],
    property: TransformProperty,
    [start, end]: [f32; 2],
) -> Result<(), SamplingError> {
    let steps = axes
        .iter()
        .flatten()
        .map(|axis| easing_steps(axis, start, end))
        .max()
        .expect("a channel has an animated axis");
    // All eased samples share the rotation budget for this source interval.
    samples.steps = 0;
    for step in 1..=steps {
        let prev = samples.last;
        let time = if step == steps {
            end
        } else {
            intermediate_time(start, end, step as f64 / steps as f64, prev.time)?
        };
        let key = sample(axes, time);
        if property == TransformProperty::Rotation {
            subdivide(samples, key)?;
        }
        samples.push(key);
    }
    Ok(())
}

fn sample(axes: [Option<&Axis>; 3], time: f32) -> Keyframe {
    Keyframe {
        time,
        value: axes.map(|axis| axis.map_or(0., |keys| at(keys, time))),
    }
}

fn intermediate_time(start: f32, end: f32, t: f64, last: f32) -> Result<f32, SamplingError> {
    let time = lerp(f64::from(start), f64::from(end), t) as f32;
    if time <= last || time >= end {
        return Err(SamplingError::TimePrecision);
    }
    Ok(time)
}

// Quaternion interpolation takes the shortest arc. Split long turns, and
// approximate simultaneous Euler motion with a finer angular step.
fn subdivide(
    samples: &mut Samples<impl FnMut(Keyframe)>,
    b: Keyframe,
) -> Result<(), SamplingError> {
    const MAX_STEPS: usize = 4096;
    let a = samples.last;
    let changes = angular_changes(a, b);
    let moving_axes = changes.cmpgt(DVec3::ZERO).bitmask().count_ones();
    let limit = if moving_axes > 1 {
        4. // Combined absolute change across all moving axes.
    } else {
        120. // Leave a margin below a half-turn.
    };
    // A wider time grid cannot help a turn that already exceeds the budget.
    if changes.element_sum() > limit * (MAX_STEPS - samples.steps) as f64 {
        return Err(SamplingError::RotationLimit(MAX_STEPS));
    }
    for _ in samples.steps..MAX_STEPS {
        if angular_changes(samples.last, b).element_sum() <= limit {
            return Ok(());
        }
        samples.push(next_rotation(a, b, samples.last, limit)?);
    }
    Err(SamplingError::RotationLimit(MAX_STEPS))
}

fn angular_changes(a: Keyframe, b: Keyframe) -> DVec3 {
    (DVec3::from_array(b.value) - DVec3::from_array(a.value)).abs()
}

// Each component is monotone along the chord. The farthest safe time
// leaves the fewest steps for the rest of this interval.
fn next_rotation(
    a: Keyframe,
    b: Keyframe,
    previous: Keyframe,
    limit: f64,
) -> Result<Keyframe, SamplingError> {
    let start = DVec3::from_array(a.value);
    let end = DVec3::from_array(b.value);
    // Nonnegative Float timestamps have ordered bits once -0 is normalized.
    let mut low = previous.time.abs().to_bits();
    let mut high = b.time.to_bits();
    let mut next = None;
    while high - low > 1 {
        let mid = low + (high - low) / 2;
        let time = f32::from_bits(mid);
        let t = duration(a.time, time) / duration(a.time, b.time);
        let value = start.lerp_monotonic(end, t).to_array();
        let sample = Keyframe { time, value };
        if angular_changes(previous, sample).element_sum() <= limit {
            low = mid;
            next = Some(sample);
        } else {
            high = mid;
        }
    }
    next.ok_or(SamplingError::TimePrecision)
}
