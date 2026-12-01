//! Data-driven multi-channel motion specifications ([`MotionSpec`]) and category tags
//! ([`MotionKind`]).
//!
//! Enable the `effects` Cargo feature for 137 built-in `Effect` animations,
//! 24 `Presence` component transitions, design-system springs and easings,
//! choreography helpers, interactive container modifiers, and procedural UI effects.

use crate::animatable::MotionTransform;
use crate::keyframes::{KeyframeTiming, Keyframes};
use crate::spring::Spring;

/// Category of a motion specification or built-in `Effect` (when `effects` is enabled).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MotionKind {
    /// Brings an element in: starts offset/hidden and ends at [`MotionTransform::IDENTITY`].
    Enter,
    /// Takes an element out: starts at [`MotionTransform::IDENTITY`] and ends hidden/offset.
    Exit,
    /// Draws attention: starts and ends at [`MotionTransform::IDENTITY`].
    Attention,
    /// Loops continuously until stopped or unmounted.
    Loop,
}

/// Complete specification of a multi-channel transform motion: keyframes + timing,
/// with an optional [`Spring`] override for velocity-preserving physics playback.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MotionSpec {
    /// Stack-backed keyframe stops over [`MotionTransform`].
    pub keyframes: Keyframes<MotionTransform>,
    /// Keyframe playback timing.
    pub timing: KeyframeTiming,
    /// When `Some`, drives each channel via closed-form [`Spring`] from current state
    /// to the spec's destination instead of playing intermediate keyframes.
    pub spring: Option<Spring>,
}

impl MotionSpec {
    /// Creates a [`MotionSpec`] from `keyframes` and `timing`.
    pub const fn new(keyframes: Keyframes<MotionTransform>, timing: KeyframeTiming) -> Self {
        Self {
            keyframes,
            timing,
            spring: None,
        }
    }

    /// Customizes the timing via `f`.
    #[must_use]
    pub fn timing(mut self, f: impl FnOnce(KeyframeTiming) -> KeyframeTiming) -> Self {
        self.timing = f(self.timing);
        self
    }

    /// Overrides the playback duration in milliseconds.
    #[must_use]
    pub fn duration_ms(mut self, ms: f32) -> Self {
        self.timing = self.timing.duration_ms(ms);
        self
    }

    /// Adds or overrides the start delay in milliseconds.
    #[must_use]
    pub fn delay_ms(mut self, ms: f32) -> Self {
        self.timing = self.timing.delay_ms(ms);
        self
    }

    /// Plays the motion using `spring` physics toward its destination (preserving momentum
    /// across interruptions, as in NSH `MotionSpec::spring`).
    #[must_use]
    pub const fn with_spring(mut self, spring: Spring) -> Self {
        self.spring = Some(spring);
        self
    }

    /// Returns the initial transform where this motion begins.
    #[must_use]
    pub fn start_transform(&self) -> MotionTransform {
        let resolved = self.keyframes.resolve();
        let (start, _) = resolved.end_channels(&self.timing);
        <MotionTransform as crate::Animatable>::from_channels(&start)
    }

    /// Returns the destination transform where this motion ends.
    #[must_use]
    pub fn end_transform(&self) -> MotionTransform {
        let resolved = self.keyframes.resolve();
        let (_, end) = resolved.end_channels(&self.timing);
        <MotionTransform as crate::Animatable>::from_channels(&end)
    }
}
