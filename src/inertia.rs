//! Closed-form exponential inertia / decay physics with optional bounds, elastic bounce,
//! spring-back, and detent projection.

use std::time::Duration;

use crate::spring::{MAX_SAMPLES, Spring};

/// Default deceleration factor per millisecond (matches iOS `UIScrollView` / React Native / CPUI).
pub const DEFAULT_DECELERATION: f32 = 0.998;
/// Default resting speed threshold (logical pixels per second).
pub const DEFAULT_REST_SPEED: f32 = 0.5;

/// Closed-form momentum decay driver.
///
/// Velocity decays exponentially by `deceleration` each millisecond:
/// `k = 1 - deceleration`, `x(t) = x0 + (v0 / k) * (1 - exp(-k * t_ms))`,
/// and `v(t) = v0 * exp(-k * t_ms)`.
///
/// With [`bounds`](Self::bounds), reaching a bound either clamps to rest (`bounce == 0.0`),
/// rebounds elastically preserving `bounce` of its impact speed (handling multiple bounces
/// per frame in exact closed form), or smoothly springs back if [`bounce_spring`](Self::bounce_spring)
/// is set.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Inertia {
    /// Initial velocity override in units per second (`None` preserves live velocity).
    pub velocity: Option<f32>,
    /// Velocity fraction retained per millisecond (`0.0..1.0`, default `0.998`).
    pub deceleration: f32,
    /// Optional `(min, max)` bounds.
    pub bounds: Option<(f32, f32)>,
    /// Elastic rebound coefficient in `0.0..=1.0` when hitting a bound (`0.0` stops cleanly).
    pub bounce: f32,
    /// Optional spring used to settle back into bounds when coasting past an edge.
    pub bounce_spring: Option<Spring>,
    /// Resting speed threshold in units per second.
    pub rest_speed: f32,
    /// Optional output frame-rate cap in Hz.
    pub max_fps: Option<f32>,
}

impl Default for Inertia {
    fn default() -> Self {
        Self::new()
    }
}

impl Inertia {
    /// Creates an inertia driver with default deceleration (`0.998` per ms).
    pub const fn new() -> Self {
        Self {
            velocity: None,
            deceleration: DEFAULT_DECELERATION,
            bounds: None,
            bounce: 0.0,
            bounce_spring: None,
            rest_speed: DEFAULT_REST_SPEED,
            max_fps: None,
        }
    }

    /// Creates an inertia driver with an explicit starting velocity (units per second).
    pub const fn with_velocity(mut self, velocity: f32) -> Self {
        self.velocity = Some(velocity);
        self
    }

    /// Sets the per-millisecond deceleration factor (typical values: `0.99` to `0.999`).
    #[must_use]
    pub const fn deceleration(mut self, deceleration: f32) -> Self {
        self.deceleration = deceleration;
        self
    }

    /// Sets Framer Motion-style `time_constant` in milliseconds (default ~500 ms).
    #[must_use]
    pub fn time_constant_ms(mut self, tau_ms: f32) -> Self {
        let tau = if tau_ms.is_finite() && tau_ms > 0.0 {
            tau_ms
        } else {
            1.0
        };
        self.deceleration = (1.0 - 1.0 / tau).clamp(0.0, 0.999_999);
        self
    }

    /// Constrains motion to `min..=max`.
    #[must_use]
    pub const fn bounds(mut self, min: f32, max: f32) -> Self {
        self.bounds = Some((min, max));
        self
    }

    /// Sets elastic rebound retention `0.0..=1.0` when hitting a bound.
    #[must_use]
    pub const fn bounce(mut self, bounce: f32) -> Self {
        self.bounce = bounce;
        self
    }

    /// Uses `spring` to pull values back when starting or coasting past [`bounds`](Self::bounds).
    #[must_use]
    pub const fn bounce_spring(mut self, spring: Spring) -> Self {
        self.bounce_spring = Some(spring);
        self
    }

    /// Sets the resting speed threshold in units per second.
    #[must_use]
    pub const fn rest_speed(mut self, speed: f32) -> Self {
        self.rest_speed = speed;
        self
    }

    /// Caps output updates to at most `hz` frames per second.
    #[must_use]
    pub const fn max_fps(mut self, hz: f32) -> Self {
        self.max_fps = Some(hz);
        self
    }

    /// Returns a sanitized copy safe against `NaN` and degenerate bounds.
    #[must_use]
    pub fn sanitized(self) -> Self {
        let bounds = self.bounds.filter(|&(a, b)| {
            let (lo, hi) = (a.min(b), a.max(b));
            !lo.is_nan() && !hi.is_nan() && !(lo.is_infinite() && lo == hi)
        });
        Self {
            velocity: self.velocity.map(|v| if v.is_finite() { v } else { 0.0 }),
            deceleration: if self.deceleration.is_finite() {
                self.deceleration.clamp(0.0, 0.999_999)
            } else {
                0.0
            },
            bounds,
            bounce: if self.bounce.is_finite() {
                self.bounce.clamp(0.0, 1.0)
            } else {
                0.0
            },
            bounce_spring: self.bounce_spring.map(Spring::sanitized),
            rest_speed: if self.rest_speed.is_finite() && self.rest_speed > 0.0 {
                self.rest_speed
            } else {
                DEFAULT_REST_SPEED
            },
            max_fps: self.max_fps.filter(|hz| hz.is_finite() && *hz > 0.0),
        }
    }

    /// Per-millisecond exponential decay rate $k = 1 - \text{deceleration}$.
    #[must_use]
    pub fn rate(&self) -> f64 {
        let d = if self.deceleration.is_finite() {
            f64::from(self.deceleration.clamp(0.0, 0.999_999))
        } else {
            0.0
        };
        1.0 - d
    }

    /// Projects the natural resting position from `(from, velocity)` without bounds.
    ///
    /// Useful for picking the nearest snap detent on drag release.
    #[must_use]
    pub fn project_target(&self, from: f32, velocity: f32) -> f32 {
        if !from.is_finite() || !velocity.is_finite() {
            return from;
        }
        let k = self.rate();
        let v0 = f64::from(velocity) / 1000.0;
        let projected = f64::from(from) + v0 / k;
        if projected.is_finite() {
            projected as f32
        } else {
            from
        }
    }

    /// Returns the exact closed-form time until an unbounded decay slows below `rest_speed`.
    #[must_use]
    pub fn rest_time(&self, velocity: f32) -> Duration {
        let s = self.sanitized();
        let speed = f64::from(velocity.abs()) / 1000.0;
        let threshold = f64::from(s.rest_speed) / 1000.0;
        if !speed.is_finite() || speed <= threshold {
            return Duration::ZERO;
        }
        let ms = (speed / threshold).ln() / s.rate();
        if !ms.is_finite() || ms <= 0.0 {
            Duration::ZERO
        } else {
            Duration::from_secs_f64(ms / 1000.0)
        }
    }

    /// Advances a 1D decay from `(from, velocity)` by `dt` seconds.
    ///
    /// Returns `(position, velocity, finished)`.
    #[must_use]
    pub fn step(&self, from: f32, velocity: f32, dt: f64) -> (f32, f32, bool) {
        let s = self.sanitized();
        let from = if from.is_finite() { from } else { 0.0 };
        let velocity = if velocity.is_finite() { velocity } else { 0.0 };
        let dt = if dt.is_finite() { dt.max(0.0) } else { 0.0 };

        if let Some((a, b)) = s.bounds {
            return step_bounded(from, velocity, dt, s.rate(), (a, b), s.bounce, s.rest_speed);
        }
        step_unbounded(from, velocity, dt, s.rate(), s.rest_speed)
    }

    /// Samples this inertia curve from `(from, velocity)` at `fps` until rest.
    #[must_use]
    pub fn sample(self, from: f32, velocity: f32, fps: f32) -> Vec<f32> {
        sample_decay(from, velocity, self, fps)
    }
}

/// Samples a decay curve from `(from, velocity)` at `fps` frames per second until rest
/// (capped at [`MAX_SAMPLES`]).
#[must_use]
pub fn sample_decay(from: f32, velocity: f32, inertia: Inertia, fps: f32) -> Vec<f32> {
    let fps = if fps.is_finite() && fps > 0.0 {
        fps
    } else {
        60.0
    };
    let dt = 1.0 / f64::from(fps);
    let mut pos = from;
    let mut vel = inertia.velocity.unwrap_or(velocity);
    let mut out = Vec::new();
    for _ in 0..MAX_SAMPLES {
        out.push(pos);
        let (next_pos, next_vel, done) = inertia.step(pos, vel, dt);
        pos = next_pos;
        vel = next_vel;
        if done {
            out.push(pos);
            break;
        }
    }
    out
}

fn step_unbounded(from: f32, velocity: f32, dt: f64, k: f64, rest_speed: f32) -> (f32, f32, bool) {
    let v0 = f64::from(velocity) / 1000.0;
    let t_ms = dt * 1000.0;
    let e = (-k * t_ms).exp();
    let value = f64::from(from) + (v0 / k) * (1.0 - e);
    let speed = v0 * e;
    let vel_per_sec = speed * 1000.0;
    if !value.is_finite() || !vel_per_sec.is_finite() {
        return (from, 0.0, true);
    }
    let done = vel_per_sec.abs() < f64::from(rest_speed);
    if done {
        (value as f32, 0.0, true)
    } else {
        (value as f32, vel_per_sec as f32, false)
    }
}

fn step_bounded(
    mut from: f32,
    mut velocity: f32,
    dt: f64,
    k: f64,
    (a, b): (f32, f32),
    bounce: f32,
    rest_speed: f32,
) -> (f32, f32, bool) {
    let (lo, hi) = (a.min(b), a.max(b));
    let mut remaining_ms = dt * 1000.0;

    // Handle up to 16 bounces within a single frame in exact closed form.
    for _ in 0..16 {
        if from < lo || from > hi {
            return (from.clamp(lo, hi), 0.0, true);
        }
        let v0 = f64::from(velocity) / 1000.0;
        let bound = if v0 > 0.0 { hi } else { lo };
        let reach = if v0 == 0.0 {
            f64::INFINITY
        } else {
            (f64::from(bound) - f64::from(from)) * k / v0
        };
        let hit_ms = if reach < 1.0 {
            Some(-(1.0 - reach.max(0.0)).ln() / k)
        } else {
            None
        };
        match hit_ms {
            Some(hit) if hit.is_finite() && hit <= remaining_ms => {
                let impact_speed = -v0 * (-k * hit).exp() * f64::from(bounce);
                from = bound;
                let impact_per_sec = impact_speed * 1000.0;
                if impact_per_sec.abs() < f64::from(rest_speed) {
                    return (bound, 0.0, true);
                }
                velocity = impact_per_sec as f32;
                remaining_ms = (remaining_ms - hit).max(0.0);
            }
            _ => {
                let (value, vel, done) =
                    step_unbounded(from, velocity, remaining_ms / 1000.0, k, rest_speed);
                return (value.clamp(lo, hi), vel, done);
            }
        }
    }
    (from.clamp(lo, hi), 0.0, true)
}
