//! Exact closed-form damped harmonic oscillator springs.
//!
//! Combines:
//! - GPUI's exact state-transition matrix (`propagator`), ramp tracking (`step_ramp`),
//!   and conservative envelope `settle_time`.
//! - NSH's `f64`-promoted overdamped two-decaying-exponentials formulation (preventing
//!   `cosh` overflow at high damping ratios) and parameter sanitization.
//! - Multi-channel batch stepping (`step_channels`), computing the propagator once per
//!   frame for all channels of an [`Animatable`](crate::Animatable) value.

use std::f64::consts::TAU;
use std::time::Duration;

use crate::animatable::MAX_CHANNELS;

const CRITICAL_DAMPING_TOLERANCE: f64 = 1e-4;
const DEFAULT_REST_DELTA: f32 = 0.001;

/// Maximum samples produced by [`sample_spring`] (one minute at 60 Hz).
pub const MAX_SAMPLES: usize = 3600;

/// Physical parameters of a damped harmonic oscillator.
///
/// Solutions are evaluated in closed form across underdamped, critically damped, and
/// overdamped regimes, making motion frame-rate independent and preserving exact
/// momentum across mid-flight target changes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spring {
    /// Spring stiffness $k$ (must be finite and positive to move).
    pub stiffness: f32,
    /// Viscous damping coefficient $c$ (finite and non-negative).
    pub damping: f32,
    /// Moving mass $m$ (must be finite and positive to move).
    pub mass: f32,
    /// Optional explicit initial velocity override (units per second).
    pub velocity: Option<f32>,
    /// Positional tolerance for settling (`None` uses the value's [`Animatable::epsilon`](crate::Animatable::epsilon)).
    pub rest_delta: Option<f32>,
    /// Velocity tolerance override for settling (`None` scales with `epsilon * natural_frequency`).
    pub rest_speed: Option<f32>,
    /// Delay before the spring starts moving.
    pub delay: Duration,
    /// Optional output frame-rate cap in Hz to reduce CPU redraw work.
    pub max_fps: Option<f32>,
}

impl Default for Spring {
    fn default() -> Self {
        Self::new(170.0, 26.0, 1.0)
    }
}

impl Spring {
    /// Creates a spring from physical parameters `(stiffness, damping, mass)`.
    pub const fn new(stiffness: f32, damping: f32, mass: f32) -> Self {
        Self {
            stiffness,
            damping,
            mass,
            velocity: None,
            rest_delta: None,
            rest_speed: None,
            delay: Duration::ZERO,
            max_fps: None,
        }
    }

    /// Creates a spring from perceptual response time in milliseconds and damping ratio $\zeta$.
    ///
    /// $\zeta = 1.0$ is critically damped (no overshoot), $\zeta < 1.0$ is bouncy/underdamped,
    /// and $\zeta > 1.0$ is overdamped.
    #[must_use]
    pub fn from_response_damping(response_ms: f32, damping_ratio: f32) -> Self {
        let response_s = (response_ms.max(1.0) as f64) / 1000.0;
        let omega = TAU / response_s;
        let stiffness = (omega * omega) as f32;
        let damping = (2.0 * f64::from(damping_ratio.max(0.0)) * omega) as f32;
        Self::new(stiffness, damping, 1.0)
    }

    /// Creates a spring from perceptual `duration` and `bounce` (in `-1.0..=1.0`, as in
    /// `SwiftUI` and Framer Motion).
    ///
    /// - `bounce == 0.0`: critically damped, no overshoot.
    /// - `bounce > 0.0`: underdamped, bouncier as `bounce` approaches `1.0`.
    /// - `bounce < 0.0`: overdamped, flatter approach.
    #[must_use]
    pub fn from_duration_bounce(duration: Duration, bounce: f32) -> Self {
        let response_ms = (duration.as_secs_f32() * 1000.0).max(1.0);
        let bounce = bounce.clamp(-0.99, 0.99);
        let zeta = if bounce >= 0.0 {
            1.0 - bounce
        } else {
            1.0 / (1.0 + bounce)
        };
        Self::from_response_damping(response_ms, zeta)
    }

    /// Crisp, responsive UI spring with subtle settle (`k = 300, c = 28, m = 1`).
    pub const fn snappy() -> Self {
        Self::new(300.0, 28.0, 1.0)
    }

    /// Playful, noticeable overshoot (`k = 260, c = 16, m = 1`).
    pub const fn bouncy() -> Self {
        Self::new(260.0, 16.0, 1.0)
    }

    /// Loose, elastic wobble (`k = 180, c = 12, m = 1`).
    pub const fn wobbly() -> Self {
        Self::new(180.0, 12.0, 1.0)
    }

    /// Fast, tight spring with almost no overshoot (`k = 420, c = 36, m = 1`).
    pub const fn stiff() -> Self {
        Self::new(420.0, 36.0, 1.0)
    }

    /// Soft, unhurried motion (`k = 120, c = 20, m = 1`).
    pub const fn gentle() -> Self {
        Self::new(120.0, 20.0, 1.0)
    }

    /// Critically damped smooth spring with zero overshoot (`k = 200, c = 28.284, m = 1`).
    pub const fn smooth() -> Self {
        Self::new(200.0, 28.284_271, 1.0)
    }

    /// Critically damped no-wobble spring (`k = 170, c = 26.077, m = 1`).
    pub const fn no_wobble() -> Self {
        Self::new(170.0, 26.076_81, 1.0)
    }

    /// Heavy, syrupy motion (`k = 280, c = 120, m = 1`).
    pub const fn molasses() -> Self {
        Self::new(280.0, 120.0, 1.0)
    }

    /// Sets stiffness $k$.
    #[must_use]
    pub const fn stiffness(mut self, stiffness: f32) -> Self {
        self.stiffness = stiffness;
        self
    }

    /// Sets viscous damping $c$.
    #[must_use]
    pub const fn damping(mut self, damping: f32) -> Self {
        self.damping = damping;
        self
    }

    /// Sets mass $m$.
    #[must_use]
    pub const fn mass(mut self, mass: f32) -> Self {
        self.mass = mass;
        self
    }

    /// Sets the damping coefficient from a damping ratio $\zeta$ for the current stiffness and mass.
    #[must_use]
    pub fn damping_ratio(mut self, ratio: f32) -> Self {
        let km = (f64::from(self.stiffness.max(0.0)) * f64::from(self.mass.max(0.0))).sqrt();
        self.damping = (2.0 * f64::from(ratio.max(0.0)) * km) as f32;
        self
    }

    /// Injects an explicit initial velocity (units per second) when this spring starts.
    #[must_use]
    pub const fn with_velocity(mut self, velocity: f32) -> Self {
        self.velocity = Some(velocity);
        self
    }

    /// Overrides the positional settling threshold.
    #[must_use]
    pub const fn with_rest_delta(mut self, delta: f32) -> Self {
        self.rest_delta = Some(delta);
        self
    }

    /// Overrides the velocity settling threshold.
    #[must_use]
    pub const fn with_rest_speed(mut self, speed: f32) -> Self {
        self.rest_speed = Some(speed);
        self
    }

    /// Sets a delay before the spring begins moving.
    #[must_use]
    pub const fn delay(mut self, delay: Duration) -> Self {
        self.delay = delay;
        self
    }

    /// Sets a delay in milliseconds before the spring begins moving.
    #[must_use]
    pub fn delay_ms(self, ms: f32) -> Self {
        let secs = if ms.is_finite() && ms > 0.0 {
            f64::from(ms) / 1000.0
        } else {
            0.0
        };
        self.delay(Duration::from_secs_f64(secs))
    }

    /// Caps output redraw updates to at most `hz` frames per second.
    #[must_use]
    pub const fn max_fps(mut self, hz: f32) -> Self {
        self.max_fps = Some(hz);
        self
    }

    /// Returns whether the physical parameters can produce valid finite spring motion.
    #[must_use]
    pub fn can_move(&self) -> bool {
        self.stiffness.is_finite()
            && self.stiffness > 0.0
            && self.mass.is_finite()
            && self.mass > 0.0
            && self.damping.is_finite()
    }

    /// Returns a sanitized copy with non-negative damping and finite velocity override.
    #[must_use]
    pub fn sanitized(self) -> Self {
        Self {
            damping: if self.damping.is_finite() {
                self.damping.max(0.0)
            } else {
                0.0
            },
            velocity: self.velocity.map(|v| if v.is_finite() { v } else { 0.0 }),
            max_fps: self.max_fps.filter(|hz| hz.is_finite() && *hz > 0.0),
            ..self
        }
    }

    /// Returns the natural angular frequency and damping ratio `(omega0, zeta)` in `f64`.
    #[must_use]
    pub fn canonical(&self) -> (f64, f64) {
        let k = f64::from(self.stiffness);
        let c = f64::from(self.damping.max(0.0));
        let m = f64::from(self.mass);
        let omega = (k / m).sqrt();
        let zeta = c / (2.0 * (k * m).sqrt());
        (omega, zeta)
    }

    /// Computes the exact $2 \times 2$ state-transition matrix for advancing a constant-target
    /// spring by `dt` seconds.
    ///
    /// Materializing the propagator once lets multi-channel animations step all channels
    /// with a single set of transcendental operations.
    #[must_use]
    pub fn propagator(&self, dt: f64) -> [[f64; 2]; 2] {
        if !self.can_move() || !dt.is_finite() || dt <= 0.0 {
            return [[1.0, 0.0], [0.0, 1.0]];
        }
        let (w0, zeta) = self.canonical();

        if zeta < 1.0 - CRITICAL_DAMPING_TOLERANCE {
            let decay = zeta * w0;
            let wd = w0 * (1.0 - zeta * zeta).sqrt();
            let e = (-decay * dt).exp();
            let (sin, cos) = (wd * dt).sin_cos();
            let sin_over_wd = sin / wd;
            [
                [e * (cos + decay * sin_over_wd), e * sin_over_wd],
                [-e * w0 * w0 * sin_over_wd, e * (cos - decay * sin_over_wd)],
            ]
        } else if zeta > 1.0 + CRITICAL_DAMPING_TOLERANCE {
            // Two decaying exponentials: avoids `cosh` overflow at large ζ or large `dt`.
            let root = (zeta * zeta - 1.0).sqrt();
            let root_sum = zeta + root;
            let slow = -w0 / root_sum;
            let fast = -w0 * root_sum;
            let denom = slow - fast;
            let e_slow = (slow * dt).exp();
            let e_fast = (fast * dt).exp();
            [
                [
                    (-fast * e_slow + slow * e_fast) / denom,
                    (e_slow - e_fast) / denom,
                ],
                [
                    slow * fast * (e_fast - e_slow) / denom,
                    (slow * e_slow - fast * e_fast) / denom,
                ],
            ]
        } else {
            let e = (-w0 * dt).exp();
            [
                [e * (1.0 + w0 * dt), e * dt],
                [-e * w0 * w0 * dt, e * (1.0 - w0 * dt)],
            ]
        }
    }

    /// Advances a 1D spring toward a constant `target` by `dt` seconds.
    #[must_use]
    pub fn step(&self, state: SpringState, target: f32, dt: f32) -> SpringState {
        if !self.can_move() {
            return SpringState {
                position: if target.is_finite() {
                    target
                } else {
                    state.position
                },
                velocity: 0.0,
            };
        }
        if !dt.is_finite() || dt <= 0.0 {
            return state;
        }
        let p = self.propagator(f64::from(dt));
        apply_propagator(p, state, target)
    }

    /// Advances a 1D spring toward a target moving at constant velocity `target_velocity`.
    ///
    /// First-order hold eliminates frame-rate-dependent lag when tracking a moving target.
    #[must_use]
    pub fn step_ramp(
        &self,
        state: SpringState,
        target: f32,
        target_velocity: f32,
        dt: f32,
    ) -> SpringState {
        if !self.can_move() || !dt.is_finite() || dt <= 0.0 {
            return self.step(state, target, dt);
        }
        let (w0, zeta) = self.canonical();
        let tv = f64::from(target_velocity);
        let dt64 = f64::from(dt);
        let lag = -2.0 * zeta * tv / w0;
        let disp = f64::from(state.position) - f64::from(target) - lag;
        let vel = f64::from(state.velocity) - tv;
        let p = self.propagator(dt64);
        let next_target = f64::from(target) + tv * dt64;

        let pos = next_target + lag + p[0][0] * disp + p[0][1] * vel;
        let v = tv + p[1][0] * disp + p[1][1] * vel;
        if pos.is_finite() && v.is_finite() {
            SpringState {
                position: pos as f32,
                velocity: v as f32,
            }
        } else {
            SpringState {
                position: next_target as f32,
                velocity: 0.0,
            }
        }
    }

    /// Steps `count` channels in place using a single shared propagator matrix.
    ///
    /// Returns `true` when every channel has settled (and snaps settled channels to `target`).
    pub fn step_channels(
        &self,
        pos: &mut [f32; MAX_CHANNELS],
        vel: &mut [f32; MAX_CHANNELS],
        target: &[f32; MAX_CHANNELS],
        count: usize,
        dt: f64,
        default_epsilon: f32,
    ) -> bool {
        let count = count.min(MAX_CHANNELS);
        if !self.can_move() {
            for i in 0..count {
                pos[i] = target[i];
                vel[i] = 0.0;
            }
            return true;
        }
        let p = self.propagator(dt);
        let (w0, _) = self.canonical();
        let pos_eps = self.rest_delta.unwrap_or(default_epsilon).max(0.0);
        let vel_eps = self.rest_speed.unwrap_or_else(|| (f64::from(pos_eps) * w0) as f32).max(0.0);

        let mut all_settled = true;
        for i in 0..count {
            let next = apply_propagator(
                p,
                SpringState {
                    position: pos[i],
                    velocity: vel[i],
                },
                target[i],
            );
            let settled = pos_eps.is_finite()
                && vel_eps.is_finite()
                && (next.position - target[i]).abs() <= pos_eps
                && next.velocity.abs() <= vel_eps;
            if settled {
                pos[i] = target[i];
                vel[i] = 0.0;
            } else {
                pos[i] = next.position;
                vel[i] = next.velocity;
                all_settled = false;
            }
        }
        all_settled
    }

    /// Tests whether `state` has settled within positional tolerance `epsilon`
    /// and matching velocity tolerance.
    #[must_use]
    pub fn is_settled(&self, state: SpringState, target: f32, epsilon: f32) -> bool {
        if !self.can_move() {
            return true;
        }
        let (w0, _) = self.canonical();
        let pos_eps = self.rest_delta.unwrap_or(epsilon);
        let vel_eps = self.rest_speed.unwrap_or_else(|| (f64::from(pos_eps) * w0) as f32);
        pos_eps.is_finite()
            && pos_eps >= 0.0
            && vel_eps.is_finite()
            && vel_eps >= 0.0
            && (state.position - target).abs() <= pos_eps
            && state.velocity.abs() <= vel_eps
    }

    /// Evaluates normalized progress from `0.0` at rest to `1.0` after `t` seconds.
    #[must_use]
    pub fn progress(&self, t: f32) -> f32 {
        self.step(SpringState::default(), 1.0, t).position
    }

    /// Computes a conservative upper bound on the time after which `state` stays settled.
    ///
    /// Returns [`Duration::MAX`] for undamped ($\zeta = 0$) or invalid springs.
    #[must_use]
    pub fn settle_time(&self, state: SpringState, target: f32, epsilon: f32) -> Duration {
        let disp = f64::from(state.position) - f64::from(target);
        let vel = f64::from(state.velocity);
        if disp == 0.0 && vel == 0.0 {
            return Duration::ZERO;
        }
        if !self.can_move() {
            return Duration::ZERO;
        }
        let (w0, zeta) = self.canonical();
        let pos_eps = f64::from(self.rest_delta.unwrap_or(epsilon));
        if !w0.is_finite()
            || w0 <= 0.0
            || !zeta.is_finite()
            || zeta <= 0.0
            || !pos_eps.is_finite()
            || pos_eps <= 0.0
        {
            return Duration::MAX;
        }
        let vel_eps = f64::from(self.rest_speed.unwrap_or((pos_eps * w0) as f32));
        if !vel_eps.is_finite() || vel_eps <= 0.0 {
            return Duration::MAX;
        }

        if zeta < 1.0 - CRITICAL_DAMPING_TOLERANCE {
            let decay = zeta * w0;
            let wd = w0 * (1.0 - zeta * zeta).sqrt();
            let sine_coeff = (vel + decay * disp) / wd;
            let pos_env = disp.hypot(sine_coeff);
            let vel_cos = wd * sine_coeff - decay * disp;
            let vel_sin = -wd * disp - decay * sine_coeff;
            let vel_env = vel_cos.hypot(vel_sin);
            find_settle_time(pos_eps, vel_eps, 0.0, w0, move |t| {
                let e = (-decay * t).exp();
                (pos_env * e, vel_env * e)
            })
        } else if zeta > 1.0 + CRITICAL_DAMPING_TOLERANCE {
            let root = (zeta * zeta - 1.0).sqrt();
            let root_sum = zeta + root;
            let slow = -w0 / root_sum;
            let fast = -w0 * root_sum;
            let denom = slow - fast;
            let slow_coeff = (vel - fast * disp) / denom;
            let fast_coeff = (slow * disp - vel) / denom;
            find_settle_time(pos_eps, vel_eps, 0.0, w0, move |t| {
                let s = slow_coeff.abs() * (slow * t).exp();
                let f = fast_coeff.abs() * (fast * t).exp();
                (s + f, slow.abs() * s + fast.abs() * f)
            })
        } else {
            let lin = vel + w0 * disp;
            let pos_c = disp.abs();
            let pos_l = lin.abs();
            let vel_c = (lin - w0 * disp).abs();
            let vel_l = w0 * lin.abs();
            let start =
                envelope_decay_start(pos_c, pos_l, w0).max(envelope_decay_start(vel_c, vel_l, w0));
            find_settle_time(pos_eps, vel_eps, start, w0, move |t| {
                let e = (-w0 * t).exp();
                ((pos_c + pos_l * t) * e, (vel_c + vel_l * t) * e)
            })
        }
    }

    /// Samples this spring from `from` to `to` at `fps` frames per second until settled
    /// (capped at [`MAX_SAMPLES`]).
    #[must_use]
    pub fn sample(self, from: f32, to: f32, fps: f32) -> Vec<f32> {
        sample_spring(from, to, self, fps)
    }
}

/// Instantaneous 1D position and velocity of a spring.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SpringState {
    /// Current position.
    pub position: f32,
    /// Current velocity in units per second.
    pub velocity: f32,
}

/// Samples a spring from `from` to `to` at `fps` frames per second until it settles
/// (up to [`MAX_SAMPLES`]).
#[must_use]
pub fn sample_spring(from: f32, to: f32, spring: Spring, fps: f32) -> Vec<f32> {
    let fps = if fps.is_finite() && fps > 0.0 {
        fps
    } else {
        60.0
    };
    let dt = 1.0 / fps;
    let spring = spring.sanitized();
    let eps = spring.rest_delta.unwrap_or(DEFAULT_REST_DELTA);
    let mut state = SpringState {
        position: from,
        velocity: spring.velocity.unwrap_or(0.0),
    };
    let mut out = Vec::new();
    for _ in 0..MAX_SAMPLES {
        out.push(state.position);
        if spring.is_settled(state, to, eps) {
            if let Some(last) = out.last_mut() {
                *last = to;
            }
            break;
        }
        state = spring.step(state, to, dt);
    }
    out
}

fn apply_propagator(p: [[f64; 2]; 2], state: SpringState, target: f32) -> SpringState {
    let target64 = f64::from(target);
    let disp = f64::from(state.position) - target64;
    let vel = f64::from(state.velocity);
    let pos = target64 + p[0][0] * disp + p[0][1] * vel;
    let next_vel = p[1][0] * disp + p[1][1] * vel;
    if pos.is_finite() && next_vel.is_finite() {
        SpringState {
            position: pos as f32,
            velocity: next_vel as f32,
        }
    } else {
        SpringState {
            position: target,
            velocity: 0.0,
        }
    }
}

fn envelope_decay_start(constant: f64, linear: f64, decay: f64) -> f64 {
    if linear == 0.0 {
        0.0
    } else {
        (1.0 / decay - constant / linear).max(0.0)
    }
}

fn find_settle_time(
    pos_eps: f64,
    vel_eps: f64,
    decay_start: f64,
    w0: f64,
    envelope: impl Fn(f64) -> (f64, f64),
) -> Duration {
    let below = |t: f64| {
        let (p, v) = envelope(t);
        p <= pos_eps && v <= vel_eps
    };
    if below(decay_start) {
        return duration_from_secs_f64(decay_start);
    }
    let mut lo = decay_start;
    let mut hi = decay_start.max(w0.recip());
    while !below(hi) {
        lo = hi;
        hi *= 2.0;
        if !hi.is_finite() || hi > 1e9 {
            return Duration::MAX;
        }
    }
    for _ in 0..40 {
        let mid = (lo + hi) * 0.5;
        if below(mid) {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    duration_from_secs_f64(hi)
}

fn duration_from_secs_f64(secs: f64) -> Duration {
    if !secs.is_finite() || secs >= Duration::MAX.as_secs_f64() {
        Duration::MAX
    } else if secs <= 0.0 {
        Duration::ZERO
    } else {
        Duration::from_secs_f64(secs)
    }
}
