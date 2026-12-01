//! Closed-form duration-based tweens with delay, repeat, direction, and easing.

use std::time::Duration;

use cpui::Theme;

use crate::easing::Easing;

/// How many times a [`Tween`] or [`Keyframes`](crate::Keyframes) plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Repeat {
    /// Plays once.
    #[default]
    Once,
    /// Plays a fixed number of iterations (`0` ends immediately at start).
    Count(u32),
    /// Repeats indefinitely until stopped or unmounted.
    Infinite,
}

impl Repeat {
    /// Returns the total number of iterations, or `None` for [`Repeat::Infinite`].
    #[must_use]
    pub const fn iterations(self) -> Option<u32> {
        match self {
            Self::Once => Some(1),
            Self::Count(n) => Some(n),
            Self::Infinite => None,
        }
    }
}

/// Direction in which iterations play (mirrors CSS `animation-direction`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum PlaybackDirection {
    /// Forward every iteration (`0 -> 1`).
    #[default]
    Normal,
    /// Backward every iteration (`1 -> 0`).
    Reverse,
    /// Forward on even iterations, backward on odd iterations.
    Alternate,
    /// Backward on even iterations, forward on odd iterations.
    AlternateReverse,
}

impl PlaybackDirection {
    /// Returns whether 0-based iteration `index` plays backwards.
    #[must_use]
    pub const fn is_reversed(self, index: u64) -> bool {
        match self {
            Self::Normal => false,
            Self::Reverse => true,
            Self::Alternate => index % 2 == 1,
            Self::AlternateReverse => index.is_multiple_of(2),
        }
    }
}

/// Configuration for a closed-form duration-based tween.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tween {
    /// Duration of one iteration.
    pub duration: Duration,
    /// Delay before the first iteration begins.
    pub delay: Duration,
    /// Timing curve applied across each iteration.
    pub easing: Easing,
    /// Iteration count.
    pub repeat: Repeat,
    /// Iteration playback direction.
    pub direction: PlaybackDirection,
    /// Optional output frame-rate cap in Hz to reduce CPU redraws.
    pub max_fps: Option<f32>,
}

impl Default for Tween {
    fn default() -> Self {
        Self::ms(250.0)
    }
}

impl Tween {
    /// Creates a tween with `duration` and default [`Easing::EaseOut`].
    pub const fn new(duration: Duration) -> Self {
        Self {
            duration,
            delay: Duration::ZERO,
            easing: Easing::EaseOut,
            repeat: Repeat::Once,
            direction: PlaybackDirection::Normal,
            max_fps: None,
        }
    }

    /// Creates a tween lasting `ms` milliseconds.
    #[must_use]
    pub fn ms(ms: f32) -> Self {
        let secs = if ms.is_finite() && ms > 0.0 {
            f64::from(ms) / 1000.0
        } else {
            0.0
        };
        Self::new(Duration::from_secs_f64(secs))
    }

    /// Creates a tween lasting `secs` seconds.
    #[must_use]
    pub fn secs(secs: f32) -> Self {
        let secs = if secs.is_finite() && secs > 0.0 {
            f64::from(secs)
        } else {
            0.0
        };
        Self::new(Duration::from_secs_f64(secs))
    }

    /// Creates a tween matching CPUI's `theme.motion` duration (multiplied by `factor`)
    /// with CPUI's signature quadratic ease-out curve.
    #[must_use]
    pub fn theme(theme: &Theme, factor: f32) -> Self {
        let secs = if factor.is_finite() && factor > 0.0 {
            (theme.motion * factor).max(0.0)
        } else {
            0.0
        };
        Self::secs(secs).ease(Easing::EASE_OUT_QUAD)
    }

    /// Sets the easing curve.
    #[must_use]
    pub const fn ease(mut self, easing: Easing) -> Self {
        self.easing = easing;
        self
    }

    /// Sets the delay before starting.
    #[must_use]
    pub const fn delay(mut self, delay: Duration) -> Self {
        self.delay = delay;
        self
    }

    /// Sets the delay in milliseconds before starting.
    #[must_use]
    pub fn delay_ms(self, ms: f32) -> Self {
        let secs = if ms.is_finite() && ms > 0.0 {
            f64::from(ms) / 1000.0
        } else {
            0.0
        };
        self.delay(Duration::from_secs_f64(secs))
    }

    /// Sets the repeat count.
    #[must_use]
    pub const fn repeat(mut self, repeat: Repeat) -> Self {
        self.repeat = repeat;
        self
    }

    /// Loops forever until stopped or unmounted.
    #[must_use]
    pub const fn infinite(mut self) -> Self {
        self.repeat = Repeat::Infinite;
        self
    }

    /// Sets the playback direction.
    #[must_use]
    pub const fn direction(mut self, direction: PlaybackDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Alternates forward and backward across iterations (`PlaybackDirection::Alternate`).
    #[must_use]
    pub const fn yoyo(mut self) -> Self {
        self.direction = PlaybackDirection::Alternate;
        self
    }

    /// Caps output updates to at most `hz` frames per second.
    #[must_use]
    pub const fn max_fps(mut self, hz: f32) -> Self {
        self.max_fps = Some(hz);
        self
    }

    /// Evaluates `(eased_progress, finished)` at `elapsed` seconds (after any initial delay).
    #[must_use]
    pub fn evaluate(&self, elapsed: f64) -> (f32, bool) {
        let dur = self.duration.as_secs_f64();
        let total_iters = self.repeat.iterations();
        if total_iters == Some(0) {
            let start = if self.direction.is_reversed(0) {
                1.0
            } else {
                0.0
            };
            return (start, true);
        }
        if !dur.is_finite() || dur <= 0.0 {
            let end_idx = total_iters.map_or(0, |n| u64::from(n.saturating_sub(1)));
            let end = if self.direction.is_reversed(end_idx) {
                0.0
            } else {
                1.0
            };
            return (end, total_iters.is_some());
        }

        let elapsed = elapsed.max(0.0);
        if let Some(count) = total_iters {
            let total_dur = dur * f64::from(count);
            if elapsed + 1e-9 >= total_dur {
                let last_idx = u64::from(count - 1);
                let end = if self.direction.is_reversed(last_idx) {
                    0.0
                } else {
                    1.0
                };
                return (end, true);
            }
        }

        let iter_idx = (elapsed / dur).floor() as u64;
        let local_t = ((elapsed - (iter_idx as f64) * dur) / dur).clamp(0.0, 1.0) as f32;
        let reversed = self.direction.is_reversed(iter_idx);
        let progress = if reversed {
            self.easing.eval(1.0 - local_t)
        } else {
            self.easing.eval(local_t)
        };
        (progress, false)
    }

    /// Returns the total active duration (excluding delay), or `None` when infinite.
    #[must_use]
    pub fn total_duration(&self) -> Option<Duration> {
        let count = self.repeat.iterations()?;
        Some(self.duration.saturating_mul(count))
    }
}
