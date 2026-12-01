//! Allocation-free multi-channel animation engines with velocity-preserving retargeting
//! and multi-pass frame safety for CPUI.

use crate::animatable::{Animatable, MAX_CHANNELS};
use crate::inertia::Inertia;
use crate::keyframes::{KeyframeTiming, ResolvedKeyframes};
use crate::transition::{MotionConfig, Playback, ReducedMotion, Transition};

/// Result of stepping a state-driven animation on a frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MotionOutput<T: Animatable> {
    /// Current animated value (quantized when `max_fps` is set; exact target once settled).
    pub value: T,
    /// Per-channel velocity in units per second (`[0..T::CHANNELS]` are active).
    pub velocity: [f32; MAX_CHANNELS],
    /// `true` once the animation has reached rest.
    pub settled: bool,
    /// `true` while the animation is actively moving and requesting repaints.
    pub active: bool,
}

impl<T: Animatable> MotionOutput<T> {
    /// Returns the first channel's velocity (convenient for scalar animations).
    #[must_use]
    pub const fn velocity_scalar(&self) -> f32 {
        self.velocity[0]
    }

    /// Returns the first two channels' velocities `(vx, vy)` (convenient for 2D motion).
    #[must_use]
    pub const fn velocity_2d(&self) -> (f32, f32) {
        (self.velocity[0], self.velocity[1])
    }

    /// Returns the slice of active channel velocities.
    #[must_use]
    pub fn velocities(&self) -> &[f32] {
        &self.velocity[..T::CHANNELS]
    }
}

/// Parameters supplied when stepping [`ChannelEngine`] on each frame or pass.
#[derive(Debug, Clone, Copy)]
pub(crate) struct StepParams {
    pub channels: usize,
    pub epsilon: f32,
    pub target: [f32; MAX_CHANNELS],
    pub initial: Option<[f32; MAX_CHANNELS]>,
    pub transition: Transition,
    pub playback: Playback,
    pub reduced: bool,
    pub time_scale: f32,
    pub max_dt: Option<f32>,
    pub now: f64,
}

/// Internal per-value multi-channel engine stored inside `ui.local_mut` or [`MotionValue`](crate::MotionValue).
///
/// All fields live inline on the stack (zero heap allocations on update).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ChannelEngine {
    pub pos: [f32; MAX_CHANNELS],
    pub vel: [f32; MAX_CHANNELS],
    pub target: [f32; MAX_CHANNELS],
    pub start: [f32; MAX_CHANNELS],
    pub initial_snapshot: [f32; MAX_CHANNELS],
    pub emitted: [f32; MAX_CHANNELS],
    pub last_now: f64,
    pub last_emit_time: f64,
    pub elapsed: f64,
    pub delay_remaining: f64,
    pub active: bool,
    pub initialized: bool,
    pub last_transition: Transition,
    pub last_playback: Playback,
}

impl Default for ChannelEngine {
    fn default() -> Self {
        Self::new_uninitialized()
    }
}

impl ChannelEngine {
    /// Creates an uninitialized engine that initializes on its first step.
    pub const fn new_uninitialized() -> Self {
        Self {
            pos: [0.0; MAX_CHANNELS],
            vel: [0.0; MAX_CHANNELS],
            target: [0.0; MAX_CHANNELS],
            start: [0.0; MAX_CHANNELS],
            initial_snapshot: [0.0; MAX_CHANNELS],
            emitted: [0.0; MAX_CHANNELS],
            last_now: 0.0,
            last_emit_time: 0.0,
            elapsed: 0.0,
            delay_remaining: 0.0,
            active: false,
            initialized: false,
            last_transition: Transition::Instant,
            last_playback: Playback::Running,
        }
    }

    /// Creates an engine already settled at `value` at timestamp `now`.
    pub fn settled_at(channels: usize, value: [f32; MAX_CHANNELS], now: f64) -> Self {
        let value = sanitize_channels(value, [0.0; MAX_CHANNELS], channels);
        Self {
            pos: value,
            vel: [0.0; MAX_CHANNELS],
            target: value,
            start: value,
            initial_snapshot: value,
            emitted: value,
            last_now: now,
            last_emit_time: now,
            elapsed: 0.0,
            delay_remaining: 0.0,
            active: false,
            initialized: true,
            last_transition: Transition::Instant,
            last_playback: Playback::Running,
        }
    }

    /// Immediately jumps to `value`, clearing velocity and stopping motion.
    pub fn jump_to(&mut self, channels: usize, value: [f32; MAX_CHANNELS], now: f64) {
        let value = sanitize_channels(value, self.pos, channels);
        self.pos = value;
        self.vel = [0.0; MAX_CHANNELS];
        self.target = value;
        self.start = value;
        self.emitted = value;
        self.last_now = now;
        self.last_emit_time = now;
        self.elapsed = 0.0;
        self.delay_remaining = 0.0;
        self.active = false;
        self.initialized = true;
    }

    /// Sets channel velocities explicitly (e.g. from a drag release or impulse).
    pub fn set_velocity(&mut self, channels: usize, velocity: [f32; MAX_CHANNELS]) {
        for i in 0..channels.min(MAX_CHANNELS) {
            self.vel[i] = if velocity[i].is_finite() {
                velocity[i]
            } else {
                0.0
            };
        }
    }

    /// Starts an inertia coast from the current position and velocity.
    pub fn start_inertia(&mut self, channels: usize, inertia: Inertia, now: f64) {
        let s = inertia.sanitized();
        if let Some(v) = s.velocity {
            self.vel[..channels.min(MAX_CHANNELS)].fill(v);
        }
        self.start = self.pos;
        self.last_transition = Transition::Inertia(s);
        self.last_playback = Playback::Running;
        self.last_now = now;
        self.last_emit_time = now;
        self.emitted = self.pos;
        self.elapsed = 0.0;
        self.delay_remaining = 0.0;
        self.initialized = true;
        self.active =
            self.vel[..channels.min(MAX_CHANNELS)].iter().any(|v| v.abs() >= s.rest_speed);
        if let Some((a, b)) = s.bounds {
            let (lo, hi) = (a.min(b), a.max(b));
            if self.pos[..channels.min(MAX_CHANNELS)].iter().any(|&p| p < lo || p > hi) {
                self.active = true;
            }
        }
    }

    /// Steps the engine cleanly, handling CPUI's multi-pass frames without double-stepping.
    pub fn update(
        &mut self,
        params: StepParams,
    ) -> ([f32; MAX_CHANNELS], [f32; MAX_CHANNELS], bool) {
        let count = params.channels.min(MAX_CHANNELS);
        let fallback = if self.initialized {
            self.pos
        } else {
            params.initial.unwrap_or([0.0; MAX_CHANNELS])
        };
        let target = sanitize_channels(params.target, fallback, count);

        // 1. First-time initialization.
        if !self.initialized {
            let init_pos =
                params.initial.map(|v| sanitize_channels(v, target, count)).unwrap_or(target);
            self.pos = init_pos;
            self.initial_snapshot = init_pos;
            self.start = init_pos;
            self.target = target;
            self.vel = [0.0; MAX_CHANNELS];
            self.emitted = init_pos;
            self.last_now = params.now;
            self.last_emit_time = params.now;
            self.elapsed = 0.0;
            self.last_transition = params.transition;
            self.last_playback = params.playback;
            self.initialized = true;

            if let Transition::Spring(s) = params.transition {
                if let Some(v) = s.sanitized().velocity {
                    self.vel[..count].fill(v);
                }
            } else if let Transition::Inertia(i) = params.transition
                && let Some(v) = i.sanitized().velocity
            {
                self.vel[..count].fill(v);
            }

            let needs_move = match params.transition {
                Transition::Instant => false,
                Transition::Spring(s) => {
                    !channels_near(
                        &self.pos,
                        &target,
                        count,
                        s.rest_delta.unwrap_or(params.epsilon),
                    ) || self.vel[..count].iter().any(|&v| v != 0.0)
                }
                Transition::Tween(t) => {
                    t.repeat.iterations().is_none() || !channels_equal(&self.pos, &target, count)
                }
                Transition::Inertia(i) => {
                    let s = i.sanitized();
                    self.vel[..count].iter().any(|v| v.abs() >= s.rest_speed)
                }
            };

            if params.reduced || matches!(params.playback, Playback::Completed) {
                self.snap_to(target, count, params.now);
                return (self.emitted, self.vel, false);
            }
            if matches!(params.playback, Playback::Cancelled) {
                self.snap_to(self.initial_snapshot, count, params.now);
                return (self.emitted, self.vel, false);
            }
            if matches!(params.playback, Playback::Stopped) {
                self.vel = [0.0; MAX_CHANNELS];
                self.active = false;
                return (self.emitted, self.vel, false);
            }
            if matches!(params.playback, Playback::Paused) {
                self.active = false;
                return (self.emitted, self.vel, false);
            }

            if needs_move {
                self.delay_remaining = params.transition.configured_delay().as_secs_f64();
                self.active = true;
            } else {
                self.pos = target;
                self.emitted = target;
                self.active = false;
            }
            return (self.emitted, self.vel, self.active);
        }

        // 2. Reduced motion or non-running playback overrides.
        if params.reduced {
            self.last_playback = params.playback;
            self.last_transition = params.transition;
            let dest = match params.transition {
                Transition::Inertia(i) => {
                    let s = i.sanitized();
                    let mut d = self.pos;
                    if let Some((a, b)) = s.bounds {
                        let (lo, hi) = (a.min(b), a.max(b));
                        for v in &mut d[..count] {
                            *v = v.clamp(lo, hi);
                        }
                    }
                    d
                }
                _ => target,
            };
            self.snap_to(dest, count, params.now);
            return (self.emitted, self.vel, false);
        }

        match params.playback {
            Playback::Paused => {
                self.last_now = params.now;
                self.last_playback = Playback::Paused;
                return (self.emitted, self.vel, false);
            }
            Playback::Stopped => {
                self.vel = [0.0; MAX_CHANNELS];
                self.active = false;
                self.last_now = params.now;
                self.last_playback = Playback::Stopped;
                return (self.emitted, self.vel, false);
            }
            Playback::Completed => {
                self.last_playback = Playback::Completed;
                self.snap_to(target, count, params.now);
                return (self.emitted, self.vel, false);
            }
            Playback::Cancelled => {
                self.last_playback = Playback::Cancelled;
                self.snap_to(self.initial_snapshot, count, params.now);
                return (self.emitted, self.vel, false);
            }
            Playback::Running => {}
        }

        // 3. Advance physics for previously active motion when time actually moved forward
        //    (Pass 1 of a new frame). On Pass 2..4 of the same frame `raw_dt == 0.0`,
        //    so physics is NOT stepped twice.
        let raw_dt = (params.now - self.last_now).max(0.0);
        let was_active = self.active;
        let resumed_from_pause = self.last_playback == Playback::Paused;
        self.last_playback = Playback::Running;

        if (was_active || resumed_from_pause) && raw_dt > 0.0 {
            let mut dt = raw_dt * f64::from(params.time_scale.max(0.0));
            if let Some(cap) = params.max_dt {
                dt = dt.min(f64::from(cap));
            }
            self.last_now = params.now;
            self.step_active(dt, count, params.epsilon);
        } else if !was_active {
            // Idle gap before a new transition: reset clock so the new transition begins at t = 0.
            self.last_now = params.now;
        }

        // 4. Detect target or transition change and retarget seamlessly preserving velocity!
        let target_changed = !channels_equal(&self.target, &target, count);
        let transition_kind_changed = std::mem::discriminant(&self.last_transition)
            != std::mem::discriminant(&params.transition);

        if target_changed
            || (transition_kind_changed && !matches!(params.transition, Transition::Inertia(_)))
        {
            self.retarget(target, params.transition, count, params.epsilon, params.now);
        } else {
            // Keep tuning params fresh (e.g., live stiffness/damping edits).
            self.last_transition = params.transition;
        }

        // 5. Output emission with optional `max_fps` quantization (reduces CPU damage redraws).
        if !self.active {
            self.emitted = self.pos;
            self.last_emit_time = params.now;
        } else if let Some(hz) = params.transition.configured_max_fps() {
            let period = 1.0 / f64::from(hz);
            if params.now - self.last_emit_time >= period - 1e-6 || target_changed {
                self.emitted = self.pos;
                self.last_emit_time = params.now;
            }
        } else {
            self.emitted = self.pos;
            self.last_emit_time = params.now;
        }

        (self.emitted, self.vel, self.active)
    }

    fn snap_to(&mut self, dest: [f32; MAX_CHANNELS], count: usize, now: f64) {
        for i in 0..count {
            self.pos[i] = dest[i];
            self.target[i] = dest[i];
            self.start[i] = dest[i];
            self.vel[i] = 0.0;
            self.emitted[i] = dest[i];
        }
        self.last_now = now;
        self.last_emit_time = now;
        self.elapsed = 0.0;
        self.delay_remaining = 0.0;
        self.active = false;
    }

    pub(crate) fn retarget(
        &mut self,
        new_target: [f32; MAX_CHANNELS],
        transition: Transition,
        count: usize,
        epsilon: f32,
        now: f64,
    ) {
        let was_idle = !self.active;
        self.last_transition = transition;
        self.target = new_target;

        match transition {
            Transition::Instant => {
                self.snap_to(new_target, count, now);
            }
            Transition::Spring(spring) => {
                let s = spring.sanitized();
                self.start = self.pos;
                if was_idle {
                    if let Some(v) = s.velocity {
                        self.vel[..count].fill(v);
                    }
                    self.delay_remaining = s.delay.as_secs_f64();
                    self.last_emit_time = now;
                } else {
                    // Mid-flight retarget: preserve live velocity and redirect immediately!
                    self.delay_remaining = s.delay.as_secs_f64();
                }
                let eps = s.rest_delta.unwrap_or(epsilon);
                let already_settled = (0..count).all(|i| {
                    s.is_settled(
                        crate::spring::SpringState {
                            position: self.pos[i],
                            velocity: self.vel[i],
                        },
                        new_target[i],
                        eps,
                    )
                });
                if already_settled {
                    self.snap_to(new_target, count, now);
                } else {
                    self.active = true;
                }
            }
            Transition::Tween(tween) => {
                self.start = self.pos;
                self.elapsed = 0.0;
                self.delay_remaining = tween.delay.as_secs_f64();
                if was_idle {
                    self.last_emit_time = now;
                }
                if tween.delay.is_zero() && tween.duration.is_zero() {
                    let (progress, finished) = tween.evaluate(0.0);
                    if finished {
                        let mut dest = self.pos;
                        for i in 0..count {
                            dest[i] = self.start[i] + (new_target[i] - self.start[i]) * progress;
                        }
                        self.snap_to(dest, count, now);
                        return;
                    }
                }
                if tween.repeat.iterations().is_some()
                    && channels_equal(&self.pos, &new_target, count)
                {
                    self.snap_to(new_target, count, now);
                } else {
                    self.active = true;
                }
            }
            Transition::Inertia(inertia) => {
                self.start_inertia(count, inertia, now);
            }
        }
    }

    fn step_active(&mut self, mut dt: f64, count: usize, epsilon: f32) {
        if self.delay_remaining > 0.0 {
            if dt <= self.delay_remaining {
                self.delay_remaining -= dt;
                return;
            }
            dt -= self.delay_remaining;
            self.delay_remaining = 0.0;
        }

        match self.last_transition {
            Transition::Instant => {
                for i in 0..count {
                    self.pos[i] = self.target[i];
                    self.vel[i] = 0.0;
                }
                self.active = false;
            }
            Transition::Spring(spring) => {
                let s = spring.sanitized();
                let settled = s.step_channels(
                    &mut self.pos,
                    &mut self.vel,
                    &self.target,
                    count,
                    dt,
                    epsilon,
                );
                self.active = !settled;
            }
            Transition::Tween(tween) => {
                let prev = self.pos;
                self.elapsed += dt;
                let (progress, finished) = tween.evaluate(self.elapsed);
                for i in 0..count {
                    let next = if finished {
                        if progress <= 0.0 {
                            self.start[i]
                        } else if progress >= 1.0 {
                            self.target[i]
                        } else {
                            self.start[i] + (self.target[i] - self.start[i]) * progress
                        }
                    } else {
                        self.start[i] + (self.target[i] - self.start[i]) * progress
                    };
                    self.vel[i] = if !finished && dt > 1e-6 {
                        ((next - prev[i]) as f64 / dt) as f32
                    } else {
                        0.0
                    };
                    self.pos[i] = next;
                }
                self.active = !finished;
            }
            Transition::Inertia(inertia) => {
                let s = inertia.sanitized();
                let mut all_done = true;
                for i in 0..count {
                    // If a bounce_spring is configured and we are outside bounds, pull back via spring!
                    if let (Some((a, b)), Some(spring)) = (s.bounds, s.bounce_spring) {
                        let (lo, hi) = (a.min(b), a.max(b));
                        if self.pos[i] < lo || self.pos[i] > hi {
                            let bound = self.pos[i].clamp(lo, hi);
                            let next = spring.step(
                                crate::spring::SpringState {
                                    position: self.pos[i],
                                    velocity: self.vel[i],
                                },
                                bound,
                                dt as f32,
                            );
                            if spring.is_settled(next, bound, epsilon) {
                                self.pos[i] = bound;
                                self.vel[i] = 0.0;
                            } else {
                                self.pos[i] = next.position;
                                self.vel[i] = next.velocity;
                                all_done = false;
                            }
                            continue;
                        }
                    }
                    let (next_pos, next_vel, done) = s.step(self.pos[i], self.vel[i], dt);
                    self.pos[i] = next_pos;
                    self.vel[i] = next_vel;
                    if !done {
                        all_done = false;
                    }
                }
                self.active = !all_done;
            }
        }
    }
}

/// Multi-pass safe engine for [`Keyframes`](crate::Keyframes) animations.
#[derive(Debug, Clone, Copy)]
pub(crate) struct KeyframeEngine {
    pub pos: [f32; MAX_CHANNELS],
    pub vel: [f32; MAX_CHANNELS],
    pub emitted: [f32; MAX_CHANNELS],
    pub fallback_start: [f32; MAX_CHANNELS],
    pub last_now: f64,
    pub last_emit_time: f64,
    pub elapsed: f64,
    pub trigger: u64,
    pub active: bool,
    pub initialized: bool,
}

impl Default for KeyframeEngine {
    fn default() -> Self {
        Self {
            pos: [0.0; MAX_CHANNELS],
            vel: [0.0; MAX_CHANNELS],
            emitted: [0.0; MAX_CHANNELS],
            fallback_start: [0.0; MAX_CHANNELS],
            last_now: 0.0,
            last_emit_time: 0.0,
            elapsed: 0.0,
            trigger: 0,
            active: false,
            initialized: false,
        }
    }
}

impl KeyframeEngine {
    /// Steps a resolved keyframe track at frame timestamp `now`.
    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        resolved: &ResolvedKeyframes,
        timing: &KeyframeTiming,
        trigger: u64,
        playback: Playback,
        reduced: bool,
        time_scale: f32,
        max_dt: Option<f32>,
        now: f64,
    ) -> ([f32; MAX_CHANNELS], [f32; MAX_CHANNELS], bool) {
        if resolved.len == 0 {
            self.active = false;
            return (self.emitted, self.vel, false);
        }

        let (start_ch, end_ch) = resolved.end_channels(timing);
        let reduced_ch = resolved.reduced_motion_channels(timing);

        if !self.initialized {
            self.initialized = true;
            self.trigger = trigger;
            self.fallback_start = start_ch;
            self.last_now = now;
            self.last_emit_time = now;
            self.elapsed = if timing.synced { now } else { 0.0 };
        } else if trigger != self.trigger {
            self.trigger = trigger;
            self.fallback_start = self.pos;
            self.elapsed = 0.0;
            self.last_now = now;
            self.last_emit_time = now;
            self.active = true;
        }

        if reduced {
            self.pos = reduced_ch;
            self.emitted = reduced_ch;
            self.vel = [0.0; MAX_CHANNELS];
            self.active = false;
            self.last_now = now;
            return (self.emitted, self.vel, false);
        }

        match playback {
            Playback::Paused => {
                self.last_now = now;
                return (self.emitted, self.vel, false);
            }
            Playback::Stopped => {
                self.vel = [0.0; MAX_CHANNELS];
                self.active = false;
                self.last_now = now;
                return (self.emitted, self.vel, false);
            }
            Playback::Completed => {
                self.pos = end_ch;
                self.emitted = end_ch;
                self.vel = [0.0; MAX_CHANNELS];
                self.active = false;
                self.last_now = now;
                return (self.emitted, self.vel, false);
            }
            Playback::Cancelled => {
                self.pos = start_ch;
                self.emitted = start_ch;
                self.vel = [0.0; MAX_CHANNELS];
                self.active = false;
                self.last_now = now;
                return (self.emitted, self.vel, false);
            }
            Playback::Running => {}
        }

        let prev = self.pos;
        let raw_dt = (now - self.last_now).max(0.0);
        let mut dt = raw_dt * f64::from(time_scale.max(0.0));
        if let Some(cap) = max_dt {
            dt = dt.min(f64::from(cap));
        }

        if timing.synced {
            self.elapsed = now * f64::from(time_scale.max(0.0));
            self.last_now = now;
        } else if raw_dt > 0.0 {
            self.elapsed += dt;
            self.last_now = now;
        }

        let (next, finished) = resolved.evaluate(timing, self.elapsed, Some(self.fallback_start));
        if raw_dt > 1e-6 && !finished {
            for i in 0..resolved.channels.min(MAX_CHANNELS) {
                self.vel[i] = ((next[i] - prev[i]) as f64 / dt.max(1e-6)) as f32;
            }
        } else if finished {
            self.vel = [0.0; MAX_CHANNELS];
        }
        self.pos = next;
        self.active = !finished;

        if !self.active {
            self.emitted = self.pos;
            self.last_emit_time = now;
        } else if let Some(hz) = timing.max_fps.filter(|v| v.is_finite() && *v > 0.0) {
            let period = 1.0 / f64::from(hz);
            if now - self.last_emit_time >= period - 1e-6 || self.elapsed == 0.0 {
                self.emitted = self.pos;
                self.last_emit_time = now;
            }
        } else {
            self.emitted = self.pos;
            self.last_emit_time = now;
        }

        (self.emitted, self.vel, self.active)
    }
}

/// Resolves effective `(reduced, time_scale, max_dt)` from ambient [`MotionConfig`],
/// optional local override, and CPUI's current theme.
pub(crate) fn resolve_runtime_settings(
    theme: &cpui::Theme,
    reduced_override: Option<ReducedMotion>,
) -> (bool, f32, Option<f32>) {
    let cfg = MotionConfig::current();
    let policy = reduced_override.unwrap_or(cfg.reduced_motion);
    (policy.is_reduced(theme), cfg.time_scale, cfg.max_dt)
}

pub(crate) fn sanitize_channels(
    input: [f32; MAX_CHANNELS],
    fallback: [f32; MAX_CHANNELS],
    count: usize,
) -> [f32; MAX_CHANNELS] {
    let mut out = [0.0; MAX_CHANNELS];
    for i in 0..count.min(MAX_CHANNELS) {
        out[i] = if input[i].is_finite() {
            input[i]
        } else if fallback[i].is_finite() {
            fallback[i]
        } else {
            0.0
        };
    }
    out
}

pub(crate) fn channels_equal(
    a: &[f32; MAX_CHANNELS],
    b: &[f32; MAX_CHANNELS],
    count: usize,
) -> bool {
    for i in 0..count.min(MAX_CHANNELS) {
        if a[i] != b[i] {
            return false;
        }
    }
    true
}

pub(crate) fn channels_near(
    a: &[f32; MAX_CHANNELS],
    b: &[f32; MAX_CHANNELS],
    count: usize,
    eps: f32,
) -> bool {
    for i in 0..count.min(MAX_CHANNELS) {
        if (a[i] - b[i]).abs() > eps {
            return false;
        }
    }
    true
}
