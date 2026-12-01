//! Unified transition configuration, playback states, reduced-motion policy,
//! and zero-allocation ambient [`MotionConfig`] scoping.

use std::cell::RefCell;
use std::time::Duration;

use cpui::Theme;

use crate::easing::Easing;
use crate::inertia::Inertia;
use crate::spring::Spring;
use crate::tween::Tween;

/// Describes how a value transitions toward its target.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Transition {
    /// Closed-form damped harmonic oscillator preserving momentum across retargets.
    Spring(Spring),
    /// Duration and easing curve transition.
    Tween(Tween),
    /// Exponential momentum decay (optionally bounded/bouncing).
    Inertia(Inertia),
    /// Jumps to the target immediately with zero duration.
    Instant,
}

impl Default for Transition {
    fn default() -> Self {
        Self::Spring(Spring::default())
    }
}

impl Transition {
    /// Creates a spring transition with default responsive physics.
    pub const fn spring() -> Self {
        Self::Spring(Spring::new(170.0, 26.0, 1.0))
    }

    /// Creates a tween transition lasting `ms` milliseconds with [`Easing::EaseOut`].
    #[must_use]
    pub fn tween_ms(ms: f32) -> Self {
        Self::Tween(Tween::ms(ms))
    }

    /// Creates a tween matching CPUI's theme motion duration (`theme.motion * factor`).
    #[must_use]
    pub fn theme(theme: &Theme, factor: f32) -> Self {
        Self::Tween(Tween::theme(theme, factor))
    }

    /// Creates an instant jump transition.
    pub const fn instant() -> Self {
        Self::Instant
    }

    /// Adds a delay before the transition begins (applicable to [`Spring`] and [`Tween`]).
    #[must_use]
    pub fn delay(self, delay: Duration) -> Self {
        match self {
            Self::Spring(s) => Self::Spring(s.delay(delay)),
            Self::Tween(t) => Self::Tween(t.delay(delay)),
            other => other,
        }
    }

    /// Caps output updates to at most `hz` frames per second.
    #[must_use]
    pub const fn max_fps(self, hz: f32) -> Self {
        match self {
            Self::Spring(s) => Self::Spring(s.max_fps(hz)),
            Self::Tween(t) => Self::Tween(t.max_fps(hz)),
            Self::Inertia(i) => Self::Inertia(i.max_fps(hz)),
            Self::Instant => Self::Instant,
        }
    }

    /// Sets the easing curve if this is a [`Transition::Tween`].
    #[must_use]
    pub const fn ease(self, easing: Easing) -> Self {
        match self {
            Self::Tween(t) => Self::Tween(t.ease(easing)),
            other => other,
        }
    }

    /// Returns the configured initial delay.
    #[must_use]
    pub const fn configured_delay(&self) -> Duration {
        match self {
            Self::Spring(s) => s.delay,
            Self::Tween(t) => t.delay,
            Self::Inertia(_) | Self::Instant => Duration::ZERO,
        }
    }

    /// Returns the configured output frame-rate cap in Hz, if valid.
    #[must_use]
    pub fn configured_max_fps(&self) -> Option<f32> {
        let hz = match self {
            Self::Spring(s) => s.max_fps,
            Self::Tween(t) => t.max_fps,
            Self::Inertia(i) => i.max_fps,
            Self::Instant => None,
        };
        hz.filter(|v| v.is_finite() && *v > 0.0)
    }
}

impl From<Spring> for Transition {
    fn from(spring: Spring) -> Self {
        Self::Spring(spring)
    }
}

impl From<Tween> for Transition {
    fn from(tween: Tween) -> Self {
        Self::Tween(tween)
    }
}

impl From<Inertia> for Transition {
    fn from(inertia: Inertia) -> Self {
        Self::Inertia(inertia)
    }
}

/// Controls how a running animation advances and resolves its value (mirrors GPUI's `SpringPlayback`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Playback {
    /// Advances normally toward the latest target.
    #[default]
    Running,
    /// Freezes current position and velocity until resumed.
    Paused,
    /// Freezes current position and clears velocity.
    Stopped,
    /// Snaps to the latest target and clears velocity.
    Completed,
    /// Returns to the initial snapshot and clears velocity.
    Cancelled,
}

/// Policy for handling reduced motion preferences.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ReducedMotion {
    /// Respects CPUI's [`Theme::motion`]: reduced motion is active when `theme.motion <= 0.0`.
    #[default]
    FollowTheme,
    /// Always reduce motion (snap to target / resting frame).
    Always,
    /// Never reduce motion (play animations even when `theme.motion == 0.0`).
    Never,
}

impl ReducedMotion {
    /// Evaluates whether motion should be reduced for the given `theme`.
    #[must_use]
    pub fn is_reduced(self, theme: &Theme) -> bool {
        match self {
            Self::FollowTheme => theme.motion <= 0.0,
            Self::Always => true,
            Self::Never => false,
        }
    }
}

/// Subtree-wide motion settings pushed with [`MotionUiExt::motion_config`](crate::MotionUiExt::motion_config).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MotionConfig {
    /// Reduced-motion resolution policy.
    pub reduced_motion: ReducedMotion,
    /// Time multiplier (`1.0` normal, `0.25` quarter-speed slow motion for inspection).
    pub time_scale: f32,
    /// Optional per-frame `dt` cap in seconds (e.g. `Some(1.0 / 15.0)` to clamp stall spikes).
    pub max_dt: Option<f32>,
    /// Default transition used by helpers that do not specify one explicitly.
    pub default_transition: Transition,
}

impl Default for MotionConfig {
    fn default() -> Self {
        Self {
            reduced_motion: ReducedMotion::FollowTheme,
            time_scale: 1.0,
            max_dt: None,
            default_transition: Transition::Spring(Spring::snappy()),
        }
    }
}

impl MotionConfig {
    /// Creates a default motion configuration.
    pub const fn new() -> Self {
        Self {
            reduced_motion: ReducedMotion::FollowTheme,
            time_scale: 1.0,
            max_dt: None,
            default_transition: Transition::Spring(Spring::snappy()),
        }
    }

    /// Sets the reduced-motion policy.
    #[must_use]
    pub const fn reduced_motion(mut self, policy: ReducedMotion) -> Self {
        self.reduced_motion = policy;
        self
    }

    /// Sets the playback time scale (must be finite and non-negative; default `1.0`).
    #[must_use]
    pub fn time_scale(mut self, scale: f32) -> Self {
        self.time_scale = if scale.is_finite() && scale >= 0.0 {
            scale
        } else {
            1.0
        };
        self
    }

    /// Clamps individual frame steps to at most `seconds`.
    #[must_use]
    pub fn max_dt(mut self, seconds: f32) -> Self {
        self.max_dt = (seconds.is_finite() && seconds > 0.0).then_some(seconds);
        self
    }

    /// Sets the default transition for the scope.
    #[must_use]
    pub fn default_transition(mut self, transition: impl Into<Transition>) -> Self {
        self.default_transition = transition.into();
        self
    }

    /// Returns the currently active ambient [`MotionConfig`].
    #[must_use]
    pub fn current() -> Self {
        CONFIG_STACK.with(|stack| stack.borrow().top())
    }
}

const MAX_CONFIG_DEPTH: usize = 16;

struct ConfigStack {
    items: [MotionConfig; MAX_CONFIG_DEPTH],
    len: usize,
}

impl ConfigStack {
    const fn new() -> Self {
        Self {
            items: [MotionConfig::new(); MAX_CONFIG_DEPTH],
            len: 0,
        }
    }

    fn top(&self) -> MotionConfig {
        if self.len == 0 {
            MotionConfig::new()
        } else {
            self.items[self.len - 1]
        }
    }

    fn push(&mut self, cfg: MotionConfig) -> bool {
        if self.len < MAX_CONFIG_DEPTH {
            self.items[self.len] = cfg;
            self.len += 1;
            true
        } else {
            false
        }
    }

    fn pop(&mut self) {
        if self.len > 0 {
            self.len -= 1;
        }
    }
}

thread_local! {
    static CONFIG_STACK: RefCell<ConfigStack> = const { RefCell::new(ConfigStack::new()) };
}

/// Panic-safe RAII guard restoring the previous ambient [`MotionConfig`] on drop.
pub(crate) struct MotionConfigGuard {
    pushed: bool,
}

impl MotionConfigGuard {
    pub(crate) fn push(cfg: MotionConfig) -> Self {
        let pushed = CONFIG_STACK.with(|stack| stack.borrow_mut().push(cfg));
        Self { pushed }
    }
}

impl Drop for MotionConfigGuard {
    fn drop(&mut self) {
        if self.pushed {
            CONFIG_STACK.with(|stack| stack.borrow_mut().pop());
        }
    }
}

/// Runs `f` with `config` as the active ambient [`MotionConfig`].
pub fn with_motion_config<R>(config: MotionConfig, f: impl FnOnce() -> R) -> R {
    let _guard = MotionConfigGuard::push(config);
    f()
}
