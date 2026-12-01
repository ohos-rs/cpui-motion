//! App-owned standalone [`MotionValue`], piecewise range/color interpolation,
//! NSH-inspired [`DiffClamp`], and stack-backed [`Sequence`] playback.

use std::marker::PhantomData;
use std::time::Duration;

use cpui::{Color, Ui};

use crate::animatable::{Animatable, MAX_CHANNELS, OklabColor};
use crate::easing::Easing;
use crate::engine::{ChannelEngine, StepParams, resolve_runtime_settings};
use crate::inertia::Inertia;
use crate::spring::Spring;
use crate::transition::{Playback, ReducedMotion, Transition};
use crate::tween::Tween;

/// Standalone, allocation-free animated value that can live directly in your [`cpui::App`]
/// state or inside custom widgets.
///
/// Supports imperative control (`spring_to`, `tween_to`, `decay`, `jump_to`, `add_velocity`,
/// `pause`, `resume`, `stop`, `complete`, `cancel`), headless stepping via [`step`](Self::step),
/// and CPUI frame integration via [`update`](Self::update).
#[derive(Debug, Clone, Copy)]
pub struct MotionValue<T: Animatable> {
    engine: ChannelEngine,
    desired_target: [f32; MAX_CHANNELS],
    desired_transition: Transition,
    playback: Playback,
    reduced_override: Option<ReducedMotion>,
    clock: f64,
    synced_ui_clock: bool,
    _marker: PhantomData<T>,
}

impl<T: Animatable> MotionValue<T> {
    /// Creates a new [`MotionValue`] resting at `initial`.
    #[must_use]
    pub fn new(initial: T) -> Self {
        let mut ch = [0.0; MAX_CHANNELS];
        initial.to_channels(&mut ch);
        Self {
            engine: ChannelEngine::settled_at(T::CHANNELS, ch, 0.0),
            desired_target: ch,
            desired_transition: Transition::default(),
            playback: Playback::Running,
            reduced_override: None,
            clock: 0.0,
            synced_ui_clock: false,
            _marker: PhantomData,
        }
    }

    /// Returns the current animated value.
    #[must_use]
    pub fn value(&self) -> T {
        T::from_channels(&self.engine.emitted)
    }

    /// Returns the target value this motion is heading toward.
    #[must_use]
    pub fn target(&self) -> T {
        T::from_channels(&self.desired_target)
    }

    /// Returns the current first-channel velocity in units per second.
    #[must_use]
    pub const fn velocity_scalar(&self) -> f32 {
        self.engine.vel[0]
    }

    /// Returns the current 2D velocity `(vx, vy)` in units per second.
    #[must_use]
    pub const fn velocity_2d(&self) -> (f32, f32) {
        (self.engine.vel[0], self.engine.vel[1])
    }

    /// Returns all active channel velocities in units per second.
    #[must_use]
    pub fn velocities(&self) -> &[f32] {
        &self.engine.vel[..T::CHANNELS]
    }

    /// Returns `true` while the animation is actively moving.
    #[must_use]
    pub const fn is_active(&self) -> bool {
        self.engine.active
    }

    /// Returns `true` when the animation is at rest.
    #[must_use]
    pub const fn is_settled(&self) -> bool {
        !self.engine.active
    }

    /// Overrides the reduced-motion policy for this value.
    #[must_use]
    pub const fn with_reduced_motion(mut self, policy: ReducedMotion) -> Self {
        self.reduced_override = Some(policy);
        self
    }

    /// Animates toward `target` using `transition`, preserving momentum if mid-flight.
    pub fn set_target(&mut self, target: T, transition: impl Into<Transition>) {
        let mut ch = [0.0; MAX_CHANNELS];
        target.to_channels(&mut ch);
        let sanitized = crate::engine::sanitize_channels(ch, self.engine.pos, T::CHANNELS);
        self.desired_target = sanitized;
        self.desired_transition = transition.into();
        self.playback = Playback::Running;
        self.engine.retarget(
            sanitized,
            self.desired_transition,
            T::CHANNELS,
            T::epsilon(),
            self.clock,
        );
    }

    /// Springs toward `target` preserving current velocity.
    pub fn spring_to(&mut self, target: T, spring: Spring) {
        self.set_target(target, Transition::Spring(spring));
    }

    /// Tweens toward `target` over `tween`.
    pub fn tween_to(&mut self, target: T, tween: Tween) {
        self.set_target(target, Transition::Tween(tween));
    }

    /// Starts exponential inertia decay from the current position and velocity.
    pub fn decay(&mut self, inertia: Inertia) {
        self.desired_transition = Transition::Inertia(inertia);
        self.playback = Playback::Running;
        self.engine.start_inertia(T::CHANNELS, inertia, self.clock);
    }

    /// Immediately jumps to `value`, clearing velocity and stopping motion.
    pub fn jump_to(&mut self, value: T) {
        let mut ch = [0.0; MAX_CHANNELS];
        value.to_channels(&mut ch);
        self.desired_target = ch;
        self.playback = Playback::Running;
        self.engine.jump_to(T::CHANNELS, ch, self.clock);
    }

    /// Sets channel velocity directly (for hand-off from pointer gestures or impulses).
    pub fn set_velocity_channels(&mut self, vel: [f32; MAX_CHANNELS]) {
        self.engine.set_velocity(T::CHANNELS, vel);
        if vel[..T::CHANNELS].iter().any(|&v| v != 0.0) {
            self.engine.active = true;
        }
    }

    /// Adds a scalar impulse velocity to channel 0 (and marks active).
    pub fn impulse(&mut self, velocity: f32) {
        if velocity.is_finite() {
            self.engine.vel[0] += velocity;
            if self.engine.vel[0] != 0.0 {
                self.engine.active = true;
            }
        }
    }

    /// Pauses playback, keeping position and velocity intact.
    pub fn pause(&mut self) {
        self.playback = Playback::Paused;
    }

    /// Resumes paused playback.
    pub fn resume(&mut self) {
        self.playback = Playback::Running;
    }

    /// Stops where it is and clears velocity.
    pub fn stop(&mut self) {
        self.playback = Playback::Stopped;
        self.engine.vel = [0.0; MAX_CHANNELS];
        self.engine.active = false;
    }

    /// Snaps immediately to the latest target and clears velocity.
    pub fn complete(&mut self) {
        self.playback = Playback::Completed;
        self.engine.jump_to(T::CHANNELS, self.desired_target, self.clock);
    }

    /// Cancels back to the initial value and clears velocity.
    pub fn cancel(&mut self) {
        self.playback = Playback::Cancelled;
        let snap = self.engine.initial_snapshot;
        self.desired_target = snap;
        self.engine.jump_to(T::CHANNELS, snap, self.clock);
    }

    /// Advances the value by `dt` in headless/standalone mode and returns the new value.
    pub fn step(&mut self, dt: Duration) -> T {
        self.clock += dt.as_secs_f64().max(0.0);
        let (emitted, _, _) = self.engine.update(StepParams {
            channels: T::CHANNELS,
            epsilon: T::epsilon(),
            target: self.desired_target,
            initial: None,
            transition: self.desired_transition,
            playback: self.playback,
            reduced: matches!(self.reduced_override, Some(ReducedMotion::Always)),
            time_scale: 1.0,
            max_dt: None,
            now: self.clock,
        });
        T::from_channels(&emitted)
    }

    /// Advances the value using CPUI's frame clock (`ui.elapsed()`), respects
    /// `ui.theme().motion` and ambient [`MotionConfig`](crate::MotionConfig), and
    /// calls `ui.request_repaint()` while active.
    pub fn update(&mut self, ui: &mut Ui<'_>) -> T {
        let now = ui.elapsed().as_secs_f64();
        if !self.synced_ui_clock {
            self.synced_ui_clock = true;
            self.clock = now;
            self.engine.last_now = now;
            self.engine.last_emit_time = now;
        }
        self.clock = now;
        let theme = ui.theme();
        let (reduced, time_scale, max_dt) = resolve_runtime_settings(&theme, self.reduced_override);
        let (emitted, _, active) = self.engine.update(StepParams {
            channels: T::CHANNELS,
            epsilon: T::epsilon(),
            target: self.desired_target,
            initial: None,
            transition: self.desired_transition,
            playback: self.playback,
            reduced,
            time_scale,
            max_dt,
            now,
        });
        if active {
            ui.request_repaint();
        }
        T::from_channels(&emitted)
    }
}

/// How piecewise interpolation behaves outside the input range (mirrors NSH & React Native).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Extrapolate {
    /// Clamps output to the nearest endpoint (default).
    #[default]
    Clamp,
    /// Continues the end segment linearly past the bounds.
    Extend,
    /// Passes the input value through unchanged outside the range.
    Identity,
}

/// Options for [`interpolate_range_with`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Interpolation {
    /// Extrapolation below the first input stop.
    pub extrapolate_left: Extrapolate,
    /// Extrapolation above the last input stop.
    pub extrapolate_right: Extrapolate,
    /// Easing applied within each segment.
    pub easing: Easing,
}

impl Default for Interpolation {
    fn default() -> Self {
        Self {
            extrapolate_left: Extrapolate::Clamp,
            extrapolate_right: Extrapolate::Clamp,
            easing: Easing::Linear,
        }
    }
}

impl Interpolation {
    /// Sets both left and right extrapolation modes.
    #[must_use]
    pub const fn extrapolate(mut self, mode: Extrapolate) -> Self {
        self.extrapolate_left = mode;
        self.extrapolate_right = mode;
        self
    }

    /// Sets the extrapolation mode below the input range.
    #[must_use]
    pub const fn extrapolate_left(mut self, mode: Extrapolate) -> Self {
        self.extrapolate_left = mode;
        self
    }

    /// Sets the extrapolation mode above the input range.
    #[must_use]
    pub const fn extrapolate_right(mut self, mode: Extrapolate) -> Self {
        self.extrapolate_right = mode;
        self
    }

    /// Sets per-segment easing.
    #[must_use]
    pub const fn ease(mut self, easing: Easing) -> Self {
        self.easing = easing;
        self
    }
}

/// Maps `value` through piecewise stops `(input, output)` with [`Extrapolate::Clamp`]
/// or the requested `extrapolate` mode.
#[must_use]
pub fn interpolate_range(
    value: f32,
    input: &[f32],
    output: &[f32],
    extrapolate: Extrapolate,
) -> f32 {
    interpolate_range_with(
        value,
        input,
        output,
        Interpolation::default().extrapolate(extrapolate),
    )
}

/// Maps `value` through piecewise stops `(input, output)` with custom extrapolation and easing.
#[must_use]
pub fn interpolate_range_with(
    value: f32,
    input: &[f32],
    output: &[f32],
    options: Interpolation,
) -> f32 {
    let n = input.len().min(output.len());
    if n == 0 {
        return value;
    }
    if n == 1 {
        return output[0];
    }
    if value <= input[0] {
        return match options.extrapolate_left {
            Extrapolate::Clamp => output[0],
            Extrapolate::Identity => value,
            Extrapolate::Extend => {
                let span = input[1] - input[0];
                if span.abs() < 1e-12 {
                    output[0]
                } else {
                    let t = (value - input[0]) / span;
                    output[0] + (output[1] - output[0]) * t
                }
            }
        };
    }
    let last = n - 1;
    if value >= input[last] {
        return match options.extrapolate_right {
            Extrapolate::Clamp => output[last],
            Extrapolate::Identity => value,
            Extrapolate::Extend => {
                let span = input[last] - input[last - 1];
                if span.abs() < 1e-12 {
                    output[last]
                } else {
                    let t = (value - input[last - 1]) / span;
                    output[last - 1] + (output[last] - output[last - 1]) * t
                }
            }
        };
    }

    let mut seg = 0;
    for i in 0..last {
        if value >= input[i] && value <= input[i + 1] {
            seg = i;
            break;
        }
    }
    let span = input[seg + 1] - input[seg];
    if span.abs() < 1e-12 {
        return output[seg + 1];
    }
    let t = ((value - input[seg]) / span).clamp(0.0, 1.0);
    let eased = options.easing.eval(t);
    output[seg] + (output[seg + 1] - output[seg]) * eased
}

/// Interpolates across a slice of sRGB [`Color`] stops corresponding to increasing `input` stops.
#[must_use]
pub fn interpolate_colors(value: f32, input: &[f32], colors: &[Color]) -> Color {
    interpolate_animatable(value, input, colors, Easing::Linear)
}

/// Interpolates across a slice of colors in perceptual Oklab color space.
#[must_use]
pub fn interpolate_oklab_colors(value: f32, input: &[f32], colors: &[Color]) -> Color {
    let n = input.len().min(colors.len());
    if n == 0 {
        return Color::hex(0);
    }
    if n == 1 || value <= input[0] {
        return colors[0];
    }
    let last = n - 1;
    if value >= input[last] {
        return colors[last];
    }
    let mut seg = 0;
    for i in 0..last {
        if value >= input[i] && value <= input[i + 1] {
            seg = i;
            break;
        }
    }
    let span = input[seg + 1] - input[seg];
    let t = if span.abs() < 1e-12 {
        1.0
    } else {
        ((value - input[seg]) / span).clamp(0.0, 1.0)
    };
    OklabColor(colors[seg]).lerp(OklabColor(colors[seg + 1]), t).into_color()
}

/// Interpolates across any slice of [`Animatable`] stops with clamped endpoints and segment easing.
///
/// # Panics
///
/// Panics if either `input` or `outputs` is empty.
#[must_use]
pub fn interpolate_animatable<T: Animatable>(
    value: f32,
    input: &[f32],
    outputs: &[T],
    easing: Easing,
) -> T {
    let n = input.len().min(outputs.len());
    assert!(n > 0, "interpolate_animatable requires at least one stop");
    if n == 1 || value <= input[0] {
        return outputs[0];
    }
    let last = n - 1;
    if value >= input[last] {
        return outputs[last];
    }
    let mut seg = 0;
    for i in 0..last {
        if value >= input[i] && value <= input[i + 1] {
            seg = i;
            break;
        }
    }
    let span = input[seg + 1] - input[seg];
    let t = if span.abs() < 1e-12 {
        1.0
    } else {
        ((value - input[seg]) / span).clamp(0.0, 1.0)
    };
    outputs[seg].lerp(outputs[seg + 1], easing.eval(t))
}

/// Follows changes (deltas) of an input value while clamping to `[min, max]`,
/// inspired by NSH & React Native's `diffClamp`.
///
/// Ideal for scroll-linked collapsing headers that hide as the user scrolls down
/// and immediately begin reappearing as soon as the user scrolls up — regardless
/// of how far down the page they are.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DiffClamp {
    min: f32,
    max: f32,
    last_input: Option<f32>,
    value: f32,
    reached_max: bool,
    snap_engine: Option<ChannelEngine>,
}

impl DiffClamp {
    /// Creates a [`DiffClamp`] bounded to `[min, max]`, starting at `min`.
    pub fn new(min: f32, max: f32) -> Self {
        let (lo, hi) = (min.min(max), min.max(max));
        Self {
            min: lo,
            max: hi,
            last_input: None,
            value: lo,
            reached_max: false,
            snap_engine: None,
        }
    }

    /// Updates dynamic bounds `[min, max]` and clamps immediately.
    pub fn set_bounds(&mut self, min: f32, max: f32) {
        let (lo, hi) = (min.min(max), min.max(max));
        self.min = lo;
        self.max = hi;
        self.value = self.value.clamp(lo, hi);
    }

    /// Feeds the latest upstream `input` (for example a scroll offset) and returns the clamped output.
    pub fn feed(&mut self, input: f32) -> f32 {
        if !input.is_finite() {
            return self.value;
        }
        if let Some(prev) = self.last_input {
            let delta = input - prev;
            if delta.abs() > 1e-6 {
                // Direct user movement cancels any ongoing snap settle.
                self.snap_engine = None;
                self.value = (self.value + delta).clamp(self.min, self.max);
            }
        }
        self.last_input = Some(input);
        if input >= self.max {
            self.reached_max = true;
        }
        self.value
    }

    /// Triggers NSH-style settling toward the nearer bound (`min` or `max`) over `duration`
    /// (typically 200 ms) when scrolling comes to rest.
    ///
    /// Only snaps to `max` if the input has actually reached `max` at least once, preventing
    /// a header from hiding near the very top of a page.
    pub fn settle(&mut self, now: f64, duration: Duration) {
        let mid = (self.min + self.max) * 0.5;
        let target = if self.reached_max && self.value >= mid {
            self.max
        } else {
            self.min
        };
        if (self.value - target).abs() <= 1e-4 {
            self.value = target;
            self.snap_engine = None;
            return;
        }
        let mut ch = [0.0; MAX_CHANNELS];
        ch[0] = self.value;
        let mut eng = ChannelEngine::settled_at(1, ch, now);
        let mut tgt = [0.0; MAX_CHANNELS];
        tgt[0] = target;
        let _ = eng.update(StepParams {
            channels: 1,
            epsilon: 0.001,
            target: tgt,
            initial: None,
            transition: Transition::Tween(Tween::new(duration).ease(Easing::EaseOut)),
            playback: Playback::Running,
            reduced: false,
            time_scale: 1.0,
            max_dt: None,
            now,
        });
        self.snap_engine = Some(eng);
    }

    /// Advances any active snap settling at time `now` and returns `(value, active)`.
    pub fn step_settle(&mut self, now: f64, reduced: bool) -> (f32, bool) {
        let Some(eng) = &mut self.snap_engine else {
            return (self.value, false);
        };
        let tgt = eng.target;
        let tr = eng.last_transition;
        let (emitted, _, active) = eng.update(StepParams {
            channels: 1,
            epsilon: 0.001,
            target: tgt,
            initial: None,
            transition: tr,
            playback: Playback::Running,
            reduced,
            time_scale: 1.0,
            max_dt: None,
            now,
        });
        self.value = emitted[0].clamp(self.min, self.max);
        if !active {
            self.snap_engine = None;
        }
        (self.value, active)
    }

    /// Returns the current clamped value.
    #[must_use]
    pub const fn value(&self) -> f32 {
        self.value
    }
}

/// Maximum inline steps inside a stack-backed [`Sequence`].
pub const MAX_SEQUENCE_STEPS: usize = 8;

/// A single step inside a [`Sequence`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SequenceStep<T: Animatable> {
    /// Transitions toward `target` using `transition`.
    To {
        /// Target value for this step.
        target: T,
        /// Transition driving this step.
        transition: Transition,
    },
    /// Holds the current value for `duration`.
    Delay(Duration),
}

/// Stack-backed sequential animation choreography (zero heap allocations).
///
/// Each step begins on the exact moment the previous step settles, preserving momentum
/// when chaining springs and tweens.
#[derive(Debug, Clone, Copy)]
pub struct Sequence<T: Animatable> {
    steps: [Option<SequenceStep<T>>; MAX_SEQUENCE_STEPS],
    len: usize,
    index: usize,
    step_started: bool,
    delay_left: f64,
    in_delay: bool,
    engine: ChannelEngine,
    looping: bool,
    running: bool,
    clock: f64,
    synced_ui_clock: bool,
}

impl<T: Animatable> Sequence<T> {
    /// Creates a new sequence starting at `initial`.
    #[must_use]
    pub fn new(initial: T) -> Self {
        let mut ch = [0.0; MAX_CHANNELS];
        initial.to_channels(&mut ch);
        Self {
            steps: [None; MAX_SEQUENCE_STEPS],
            len: 0,
            index: 0,
            step_started: false,
            delay_left: 0.0,
            in_delay: false,
            engine: ChannelEngine::settled_at(T::CHANNELS, ch, 0.0),
            looping: false,
            running: true,
            clock: 0.0,
            synced_ui_clock: false,
        }
    }

    /// Appends a transition step to `target`.
    #[must_use]
    pub fn then(mut self, target: T, transition: impl Into<Transition>) -> Self {
        if self.len < MAX_SEQUENCE_STEPS {
            self.steps[self.len] = Some(SequenceStep::To {
                target,
                transition: transition.into(),
            });
            self.len += 1;
        }
        self
    }

    /// Appends a pause of `duration`.
    #[must_use]
    pub const fn delay(mut self, duration: Duration) -> Self {
        if self.len < MAX_SEQUENCE_STEPS {
            self.steps[self.len] = Some(SequenceStep::Delay(duration));
            self.len += 1;
        }
        self
    }

    /// Loops the sequence indefinitely after reaching the final step.
    #[must_use]
    pub const fn looping(mut self, looping: bool) -> Self {
        self.looping = looping;
        self
    }

    /// Restarts the sequence from step 0 at its current value.
    pub fn restart(&mut self) {
        self.index = 0;
        self.step_started = false;
        self.delay_left = 0.0;
        self.in_delay = false;
        self.running = true;
    }

    /// Returns the current animated value.
    #[must_use]
    pub fn value(&self) -> T {
        T::from_channels(&self.engine.emitted)
    }

    /// Returns whether the sequence is still running.
    #[must_use]
    pub const fn is_running(&self) -> bool {
        self.running
    }

    /// Advances the sequence by `dt` seconds in standalone mode.
    pub fn step(&mut self, dt: Duration) -> T {
        let now = self.clock + dt.as_secs_f64().max(0.0);
        self.advance_to(now, false, 1.0, None);
        self.value()
    }

    /// Advances the sequence using CPUI's frame clock and requests repaints while running.
    pub fn update(&mut self, ui: &mut Ui<'_>) -> T {
        let now = ui.elapsed().as_secs_f64();
        if !self.synced_ui_clock {
            self.synced_ui_clock = true;
            self.clock = now;
            self.engine.last_now = now;
            self.engine.last_emit_time = now;
        }
        let theme = ui.theme();
        let (reduced, time_scale, max_dt) = resolve_runtime_settings(&theme, None);
        self.advance_to(now, reduced, time_scale, max_dt);
        if self.running {
            ui.request_repaint();
        }
        self.value()
    }

    fn advance_to(&mut self, now: f64, reduced: bool, time_scale: f32, max_dt: Option<f32>) {
        if !self.running || self.len == 0 {
            self.clock = now;
            self.running = false;
            return;
        }

        if reduced {
            // Land on the final step's target immediately.
            for i in (0..self.len).rev() {
                if let Some(SequenceStep::To { target, .. }) = self.steps[i] {
                    let mut ch = [0.0; MAX_CHANNELS];
                    target.to_channels(&mut ch);
                    self.engine.jump_to(T::CHANNELS, ch, now);
                    break;
                }
            }
            self.clock = now;
            self.running = false;
            return;
        }

        let prev_clock = self.clock;
        let mut remaining_dt = (now - prev_clock).max(0.0) * f64::from(time_scale.max(0.0));
        self.clock = now;

        for _ in 0..MAX_SEQUENCE_STEPS {
            if self.index >= self.len {
                if self.looping {
                    self.index = 0;
                    self.step_started = false;
                } else {
                    self.running = false;
                    return;
                }
            }
            match self.steps[self.index] {
                Some(SequenceStep::Delay(dur)) => {
                    if !self.in_delay {
                        self.delay_left = dur.as_secs_f64().max(0.0);
                        self.in_delay = true;
                    }
                    if remaining_dt >= self.delay_left {
                        remaining_dt -= self.delay_left;
                        self.delay_left = 0.0;
                        self.in_delay = false;
                        self.index += 1;
                        self.step_started = false;
                        let step_start = (now - remaining_dt).max(0.0);
                        self.engine.last_now = step_start;
                        continue;
                    }
                    self.delay_left -= remaining_dt;
                    self.engine.last_now = now;
                    return;
                }
                Some(SequenceStep::To { target, transition }) => {
                    let mut ch = [0.0; MAX_CHANNELS];
                    target.to_channels(&mut ch);
                    let sanitized =
                        crate::engine::sanitize_channels(ch, self.engine.pos, T::CHANNELS);
                    if !self.step_started {
                        let step_start = (now - remaining_dt).max(0.0);
                        self.engine.last_now = step_start;
                        self.engine.retarget(
                            sanitized,
                            transition,
                            T::CHANNELS,
                            T::epsilon(),
                            step_start,
                        );
                        self.step_started = true;
                    }
                    // For finite tweens, carry any overshoot time seamlessly into the next step!
                    let overshoot = match transition {
                        Transition::Tween(tw) => tw.total_duration().map(|total| {
                            let needed = (tw.delay.as_secs_f64() + total.as_secs_f64())
                                - (self.engine.delay_remaining + self.engine.elapsed);
                            (remaining_dt - needed.max(0.0)).max(0.0)
                        }),
                        _ => None,
                    };
                    let (_, _, active) = self.engine.update(StepParams {
                        channels: T::CHANNELS,
                        epsilon: T::epsilon(),
                        target: sanitized,
                        initial: None,
                        transition,
                        playback: Playback::Running,
                        reduced: false,
                        time_scale,
                        max_dt,
                        now,
                    });
                    if !active {
                        self.index += 1;
                        self.step_started = false;
                        remaining_dt = overshoot.unwrap_or(0.0);
                        if self.index >= self.len && !self.looping {
                            self.running = false;
                            return;
                        }
                        if remaining_dt > 0.0 {
                            continue;
                        }
                        return;
                    }
                    return;
                }
                None => {
                    self.running = false;
                    return;
                }
            }
        }
    }
}
