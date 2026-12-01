//! Allocation-free easing curves: CSS cubic Bézier, CSS `steps()`, analytic curves,
//! and custom function pointers.
//!
//! All [`Easing`] values are `Copy` data (zero `Rc`/`Box` allocations) and safely
//! handle non-finite parameters.

use std::f32::consts::PI;

/// Direction in which an analytic [`Curve`] is applied.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum EaseMode {
    /// Starts slowly and accelerates.
    In,
    /// Starts quickly and decelerates to rest.
    #[default]
    Out,
    /// Accelerates through the first half and decelerates through the second.
    InOut,
}

impl EaseMode {
    /// Returns the time-reversed ease mode (`In <-> Out`, `InOut` stays `InOut`).
    #[must_use]
    pub const fn reversed(self) -> Self {
        match self {
            Self::In => Self::Out,
            Self::Out => Self::In,
            Self::InOut => Self::InOut,
        }
    }
}

/// Analytic easing curve families (evaluated in their `In` form and shaped by [`EaseMode`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Curve {
    /// Quadratic ($t^2$).
    Quad,
    /// Cubic ($t^3$).
    Cubic,
    /// Quartic ($t^4$).
    Quart,
    /// Quintic ($t^5$).
    Quint,
    /// Arbitrary polynomial ($t^n$).
    Poly(f32),
    /// Sinusoidal.
    Sine,
    /// Circular arc.
    Circ,
    /// Exponential.
    Expo,
    /// Pulls back before moving forward with overshoot factor `s` (default `1.70158`).
    Back(f32),
    /// Elastic oscillation with bounciness factor (default `1.0`).
    Elastic(f32),
    /// Bouncing curve.
    Bounce,
}

impl Curve {
    /// Standard CSS/Penner back overshoot constant (`1.70158`).
    pub const BACK_DEFAULT: f32 = 1.701_58;

    /// Returns whether all numeric parameters of this curve are finite.
    #[must_use]
    pub fn is_finite(self) -> bool {
        match self {
            Self::Poly(n) | Self::Back(n) | Self::Elastic(n) => n.is_finite(),
            _ => true,
        }
    }
}

/// CSS Easing Functions Level 2 step timing jump positions for [`Easing::Steps`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum StepPosition {
    /// First jump occurs at the start of the interval (`t = 0`).
    JumpStart,
    /// Last jump occurs at the end of the interval (`t = 1`).
    #[default]
    JumpEnd,
    /// Neither `0` nor `1` jumps; `count - 1` jumps spread across the interval.
    JumpNone,
    /// Jumps occur at both `0` and `1`; `count + 1` jumps total.
    JumpBoth,
}

impl StepPosition {
    /// Returns the time-reversed step position.
    #[must_use]
    pub const fn reversed(self) -> Self {
        match self {
            Self::JumpStart => Self::JumpEnd,
            Self::JumpEnd => Self::JumpStart,
            Self::JumpNone => Self::JumpNone,
            Self::JumpBoth => Self::JumpBoth,
        }
    }
}

/// A `Copy`, zero-allocation timing curve mapping normalized time `t` in `0.0..=1.0`
/// to an eased progress value (which may overshoot outside `0.0..=1.0`).
#[derive(Debug, Clone, Copy, Default)]
pub enum Easing {
    /// Constant velocity (`t`).
    Linear,
    /// CSS `ease`: `cubic-bezier(0.25, 0.1, 0.25, 1.0)`.
    Ease,
    /// CSS `ease-in`: `cubic-bezier(0.42, 0.0, 1.0, 1.0)`.
    EaseIn,
    /// CSS `ease-out`: `cubic-bezier(0.0, 0.0, 0.58, 1.0)`.
    #[default]
    EaseOut,
    /// CSS `ease-in-out`: `cubic-bezier(0.42, 0.0, 0.58, 1.0)`.
    EaseInOut,
    /// Arbitrary CSS `cubic-bezier(x1, y1, x2, y2)`.
    ///
    /// `y1` and `y2` are unclamped and may overshoot `0.0..=1.0`.
    CubicBezier(f32, f32, f32, f32),
    /// Analytic curve shaped by [`EaseMode`].
    Curve(Curve, EaseMode),
    /// Discrete CSS `steps(count, position)`.
    Steps(u32, StepPosition),
    /// Custom pure function pointer `fn(f32) -> f32`.
    Custom(fn(f32) -> f32),
}

impl PartialEq for Easing {
    fn eq(&self, other: &Self) -> bool {
        match (*self, *other) {
            (Self::Linear, Self::Linear)
            | (Self::Ease, Self::Ease)
            | (Self::EaseIn, Self::EaseIn)
            | (Self::EaseOut, Self::EaseOut)
            | (Self::EaseInOut, Self::EaseInOut) => true,
            (Self::CubicBezier(a1, b1, c1, d1), Self::CubicBezier(a2, b2, c2, d2)) => {
                a1 == a2 && b1 == b2 && c1 == c2 && d1 == d2
            }
            (Self::Curve(c1, m1), Self::Curve(c2, m2)) => c1 == c2 && m1 == m2,
            (Self::Steps(n1, p1), Self::Steps(n2, p2)) => n1 == n2 && p1 == p2,
            (Self::Custom(f1), Self::Custom(f2)) => std::ptr::fn_addr_eq(f1, f2),
            _ => false,
        }
    }
}

impl Easing {
    /// Strong deceleration curve (`cubic-bezier(0.16, 1.0, 0.3, 1.0)`), ideal for entrances.
    pub const EASE_OUT_EXPO: Self = Self::CubicBezier(0.16, 1.0, 0.3, 1.0);
    /// Strong acceleration curve (`cubic-bezier(0.5, 0.0, 0.75, 0.0)`), ideal for exits.
    pub const EASE_IN_QUART: Self = Self::CubicBezier(0.5, 0.0, 0.75, 0.0);
    /// Slight overshoot deceleration (`cubic-bezier(0.34, 1.56, 0.64, 1.0)`).
    pub const EASE_OUT_BACK: Self = Self::CubicBezier(0.34, 1.56, 0.64, 1.0);
    /// Smooth symmetric sine (`cubic-bezier(0.37, 0.0, 0.63, 1.0)`).
    pub const EASE_IN_OUT_SINE: Self = Self::CubicBezier(0.37, 0.0, 0.63, 1.0);
    /// Quadratic ease-out (matches CPUI's built-in transition feel).
    pub const EASE_OUT_QUAD: Self = Self::Curve(Curve::Quad, EaseMode::Out);
    /// Quadratic ease-in-out.
    pub const EASE_IN_OUT_QUAD: Self = Self::Curve(Curve::Quad, EaseMode::InOut);
    /// Cubic ease-in.
    pub const EASE_IN_CUBIC: Self = Self::Curve(Curve::Cubic, EaseMode::In);
    /// Cubic ease-out.
    pub const EASE_OUT_CUBIC: Self = Self::Curve(Curve::Cubic, EaseMode::Out);
    /// Cubic ease-in-out.
    pub const EASE_IN_OUT_CUBIC: Self = Self::Curve(Curve::Cubic, EaseMode::InOut);
    /// Quintic ease-out (matches GPUI's `ease_out_quint`).
    pub const EASE_OUT_QUINT: Self = Self::Curve(Curve::Quint, EaseMode::Out);
    /// Heartbeat pulse curve (starts/ends at 0, peaks at 1; matches GPUI's `heartbeat`).
    pub const HEARTBEAT: Self = Self::Custom(heartbeat);

    /// Creates a `cubic-bezier(x1, y1, x2, y2)` easing.
    pub const fn cubic_bezier(x1: f32, y1: f32, x2: f32, y2: f32) -> Self {
        Self::CubicBezier(x1, y1, x2, y2)
    }

    /// Creates a `steps(count, JumpEnd)` easing.
    pub const fn steps(count: u32) -> Self {
        Self::Steps(count, StepPosition::JumpEnd)
    }

    /// Creates a `steps(count, position)` easing.
    pub const fn steps_with(count: u32, position: StepPosition) -> Self {
        Self::Steps(count, position)
    }

    /// Returns whether all numeric parameters of this easing are finite.
    #[must_use]
    pub fn is_finite(self) -> bool {
        match self {
            Self::CubicBezier(x1, y1, x2, y2) => [x1, y1, x2, y2].iter().all(|v| v.is_finite()),
            Self::Curve(curve, _) => curve.is_finite(),
            _ => true,
        }
    }

    /// Replaces invalid non-finite parameters with [`Easing::Linear`].
    #[must_use]
    pub fn sanitized(self) -> Self {
        if self.is_finite() { self } else { Self::Linear }
    }

    /// Returns the time-reversed counterpart of this easing curve for backward playback
    /// (`1.0 - self.eval(1.0 - t)`).
    #[must_use]
    pub const fn reversed(self) -> Self {
        match self {
            Self::Linear => Self::Linear,
            Self::Ease => Self::CubicBezier(0.75, 0.0, 0.75, 0.9),
            Self::EaseIn => Self::EaseOut,
            Self::EaseOut => Self::EaseIn,
            Self::EaseInOut => Self::EaseInOut,
            Self::CubicBezier(x1, y1, x2, y2) => {
                Self::CubicBezier(1.0 - x2, 1.0 - y2, 1.0 - x1, 1.0 - y1)
            }
            Self::Curve(curve, mode) => Self::Curve(curve, mode.reversed()),
            Self::Steps(count, pos) => Self::Steps(count, pos.reversed()),
            Self::Custom(f) => Self::Custom(f),
        }
    }

    /// Evaluates the easing curve at normalized time `t` (clamped to `0.0..=1.0`).
    ///
    /// If evaluation overflows or produces a non-finite value, falls back linearly to `t`.
    #[must_use]
    pub fn eval(self, t: f32) -> f32 {
        let p = if t.is_finite() {
            t.clamp(0.0, 1.0)
        } else if t.is_sign_positive() {
            1.0
        } else {
            0.0
        };
        let raw = match self.sanitized() {
            Self::Linear => p,
            Self::Ease => cubic_bezier(0.25, 0.1, 0.25, 1.0, p),
            Self::EaseIn => cubic_bezier(0.42, 0.0, 1.0, 1.0, p),
            Self::EaseOut => cubic_bezier(0.0, 0.0, 0.58, 1.0, p),
            Self::EaseInOut => cubic_bezier(0.42, 0.0, 0.58, 1.0, p),
            Self::CubicBezier(x1, y1, x2, y2) => cubic_bezier(x1, y1, x2, y2, p),
            Self::Curve(curve, mode) => eval_curve(curve, mode, p),
            Self::Steps(count, pos) => eval_steps(count, pos, p),
            Self::Custom(f) => f(p),
        };
        if raw.is_finite() { raw } else { p }
    }

    /// Evaluates the reversed curve `1.0 - self.eval(1.0 - t)` directly (works for
    /// [`Easing::Custom`] as well).
    #[must_use]
    pub fn eval_reversed(self, t: f32) -> f32 {
        match self {
            Self::Custom(_) => 1.0 - self.eval(1.0 - t.clamp(0.0, 1.0)),
            other => other.reversed().eval(t),
        }
    }

    /// Samples this easing at `count` evenly spaced points across `0.0..=1.0`
    /// into a newly allocated [`Vec`].
    #[must_use]
    pub fn sample(self, count: usize) -> Vec<f32> {
        let mut out = vec![0.0; count];
        self.sample_into(&mut out);
        out
    }

    /// Samples this easing into an existing slice with zero heap allocations.
    pub fn sample_into(self, out: &mut [f32]) {
        match out.len() {
            0 => {}
            1 => out[0] = self.eval(0.0),
            n => {
                let denom = (n - 1) as f32;
                for (i, slot) in out.iter_mut().enumerate() {
                    *slot = self.eval(i as f32 / denom);
                }
            }
        }
    }
}

/// Samples `easing` at `count` evenly spaced points across `0.0..=1.0`.
#[must_use]
pub fn sample_easing(easing: Easing, count: usize) -> Vec<f32> {
    easing.sample(count)
}

/// Heartbeat curve: a strong beat, a weaker beat, then rest (starts/ends at 0, peaks at 1).
#[must_use]
pub fn heartbeat(delta: f32) -> f32 {
    let beat = |center: f32, width: f32, height: f32| {
        let x = (delta - center) / width;
        height * (-x * x).exp()
    };
    beat(0.2, 0.06, 1.0) + beat(0.4, 0.05, 0.58)
}

fn eval_curve(curve: Curve, mode: EaseMode, p: f32) -> f32 {
    match mode {
        EaseMode::In => curve_in(curve, p),
        EaseMode::Out => 1.0 - curve_in(curve, 1.0 - p),
        EaseMode::InOut if p < 0.5 => curve_in(curve, p * 2.0) * 0.5,
        EaseMode::InOut => 1.0 - curve_in(curve, (1.0 - p) * 2.0) * 0.5,
    }
}

fn curve_in(curve: Curve, t: f32) -> f32 {
    match curve {
        Curve::Quad => t * t,
        Curve::Cubic => t * t * t,
        Curve::Quart => {
            let t2 = t * t;
            t2 * t2
        }
        Curve::Quint => {
            let t2 = t * t;
            t2 * t2 * t
        }
        Curve::Poly(n) => t.powf(n),
        Curve::Sine => 1.0 - (t * PI * 0.5).cos(),
        Curve::Circ => 1.0 - (1.0 - t * t).max(0.0).sqrt(),
        Curve::Expo => {
            if t <= 0.0 {
                0.0
            } else {
                2.0_f32.powf(10.0 * (t - 1.0))
            }
        }
        Curve::Back(s) => t * t * ((s + 1.0) * t - s),
        Curve::Elastic(bounciness) => {
            let p = bounciness * PI;
            1.0 - (t * PI * 0.5).cos().powi(3) * (t * p).cos()
        }
        Curve::Bounce => 1.0 - bounce_out(1.0 - t),
    }
}

fn bounce_out(t: f32) -> f32 {
    if t < 1.0 / 2.75 {
        7.5625 * t * t
    } else if t < 2.0 / 2.75 {
        let t = t - 1.5 / 2.75;
        7.5625 * t * t + 0.75
    } else if t < 2.5 / 2.75 {
        let t = t - 2.25 / 2.75;
        7.5625 * t * t + 0.9375
    } else {
        let t = t - 2.625 / 2.75;
        7.5625 * t * t + 0.984_375
    }
}

fn eval_steps(count: u32, position: StepPosition, p: f32) -> f32 {
    let count = match position {
        StepPosition::JumpNone => count.max(2),
        _ => count.max(1),
    } as f32;
    let jumps = match position {
        StepPosition::JumpStart | StepPosition::JumpEnd => count,
        StepPosition::JumpNone => count - 1.0,
        StepPosition::JumpBoth => count + 1.0,
    };
    let mut step = (p * count).floor();
    if matches!(position, StepPosition::JumpStart | StepPosition::JumpBoth) {
        step += 1.0;
    }
    if p >= 0.0 && step < 0.0 {
        step = 0.0;
    }
    if p <= 1.0 && step > jumps {
        step = jumps;
    }
    step / jumps
}

/// Solves CSS `cubic-bezier(x1, y1, x2, y2)` at `p` using Newton-Raphson with
/// bisection fallback.
fn cubic_bezier(x1: f32, y1: f32, x2: f32, y2: f32, p: f32) -> f32 {
    if p <= 0.0 {
        return 0.0;
    }
    if p >= 1.0 {
        return 1.0;
    }
    let (x1, x2) = (x1.clamp(0.0, 1.0), x2.clamp(0.0, 1.0));
    let bez = |a: f32, b: f32, t: f32| {
        let u = 1.0 - t;
        3.0 * u * u * t * a + 3.0 * u * t * t * b + t * t * t
    };
    let dx = |t: f32| {
        let u = 1.0 - t;
        3.0 * u * u * x1 + 6.0 * u * t * (x2 - x1) + 3.0 * t * t * (1.0 - x2)
    };
    let mut t = p;
    for _ in 0..8 {
        let err = bez(x1, x2, t) - p;
        if err.abs() < 1e-6 {
            return bez(y1, y2, t);
        }
        let d = dx(t);
        if d.abs() < 1e-6 {
            break;
        }
        t = (t - err / d).clamp(0.0, 1.0);
    }
    let (mut lo, mut hi) = (0.0_f32, 1.0_f32);
    t = p;
    for _ in 0..32 {
        let x = bez(x1, x2, t);
        if (x - p).abs() < 1e-6 {
            break;
        }
        if x < p {
            lo = t;
        } else {
            hi = t;
        }
        t = (lo + hi) * 0.5;
    }
    bez(y1, y2, t)
}
