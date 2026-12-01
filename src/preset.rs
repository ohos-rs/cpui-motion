//! Ready-made data-driven motion presets for entrances, exits, attention seekers,
//! and continuous loops — adapted from NSH and Framer Motion for CPUI.

use crate::animatable::MotionTransform;
use crate::easing::Easing;
use crate::keyframes::{Keyframe, KeyframeTiming, Keyframes};
use crate::spring::Spring;
use crate::tween::{PlaybackDirection, Repeat};

/// Category of a [`MotionPreset`].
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
    /// to the preset's destination instead of playing intermediate keyframes.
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

/// Ready-made motion presets for CPUI containers and canvases.
///
/// Distances are in logical pixels sized for controls and cards. Every preset is
/// pure `Copy` data (`MotionPreset::spec`) with zero heap allocation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum MotionPreset {
    // --- Enter ---
    /// Fades in (`opacity: 0 -> 1`, 260 ms).
    FadeIn,
    /// Fades in while rising 20 px into place (`400 ms`).
    FadeInUp,
    /// Fades in while dropping 20 px into place (`400 ms`).
    FadeInDown,
    /// Fades in from 24 px to the left (`400 ms`).
    FadeInLeft,
    /// Fades in from 24 px to the right (`400 ms`).
    FadeInRight,
    /// Slides up 48 px unfaded (sheets, toasts, drawers).
    SlideInUp,
    /// Slides down 48 px unfaded.
    SlideInDown,
    /// Slides in 48 px from the left, unfaded.
    SlideInLeft,
    /// Slides in 48 px from the right, unfaded.
    SlideInRight,
    /// Fades in while scaling from 90% to 100% (canvas/sized box).
    ZoomIn,
    /// Pops in from 55% past 100% and settles (canvas/sized box).
    PopIn,
    /// Bounces in with damped overshoot (canvas/sized box).
    BounceIn,

    // --- Exit ---
    /// Fades out (`opacity: 1 -> 0`, 200 ms).
    FadeOut,
    /// Fades out while rising 16 px away (`260 ms`).
    FadeOutUp,
    /// Fades out while dropping 16 px away (`260 ms`).
    FadeOutDown,
    /// Fades out sliding 24 px left (`260 ms`).
    FadeOutLeft,
    /// Fades out sliding 24 px right (`260 ms`).
    FadeOutRight,
    /// Slides down 48 px unfaded.
    SlideOutDown,
    /// Slides up 48 px unfaded.
    SlideOutUp,
    /// Fades out while shrinking to 90%.
    ZoomOut,
    /// Swells slightly then shrinks away.
    PopOut,

    // --- Attention ---
    /// Shakes horizontally (wrong password / invalid field).
    Shake,
    /// Gentler horizontal head shake.
    HeadShake,
    /// Rotates back and forth playfully (canvas/icons).
    Wiggle,
    /// Soft scale emphasis (canvas/sized box).
    Pulse,
    /// Double heartbeat scale pulse (like/favorite).
    Heartbeat,
    /// Hops upward and lands with subtle squash.
    Jump,
    /// Blinks opacity out and back twice.
    Flash,
    /// Shrinks, then grows with a wiggle (reward/celebration).
    Tada,

    // --- Loop ---
    /// Continuous 360° clockwise rotation (1000 ms, linear, synced).
    Spin,
    /// Gentle vertical floating up and down (1600 ms, infinite).
    Float,
    /// Soft breathing opacity & subtle scale (1800 ms, infinite).
    Breathe,
    /// Gentle pendulum sway (1600 ms, infinite).
    Sway,
    /// Bouncing ball bob (1000 ms, infinite).
    Bob,
    /// Pulsing glow opacity (2000 ms, infinite).
    Glow,
}

impl MotionPreset {
    /// Every built-in preset.
    pub const ALL: &[Self] = &[
        Self::FadeIn,
        Self::FadeInUp,
        Self::FadeInDown,
        Self::FadeInLeft,
        Self::FadeInRight,
        Self::SlideInUp,
        Self::SlideInDown,
        Self::SlideInLeft,
        Self::SlideInRight,
        Self::ZoomIn,
        Self::PopIn,
        Self::BounceIn,
        Self::FadeOut,
        Self::FadeOutUp,
        Self::FadeOutDown,
        Self::FadeOutLeft,
        Self::FadeOutRight,
        Self::SlideOutDown,
        Self::SlideOutUp,
        Self::ZoomOut,
        Self::PopOut,
        Self::Shake,
        Self::HeadShake,
        Self::Wiggle,
        Self::Pulse,
        Self::Heartbeat,
        Self::Jump,
        Self::Flash,
        Self::Tada,
        Self::Spin,
        Self::Float,
        Self::Breathe,
        Self::Sway,
        Self::Bob,
        Self::Glow,
    ];

    /// Returns the category of this preset.
    #[must_use]
    pub const fn kind(self) -> MotionKind {
        match self {
            Self::FadeIn
            | Self::FadeInUp
            | Self::FadeInDown
            | Self::FadeInLeft
            | Self::FadeInRight
            | Self::SlideInUp
            | Self::SlideInDown
            | Self::SlideInLeft
            | Self::SlideInRight
            | Self::ZoomIn
            | Self::PopIn
            | Self::BounceIn => MotionKind::Enter,
            Self::FadeOut
            | Self::FadeOutUp
            | Self::FadeOutDown
            | Self::FadeOutLeft
            | Self::FadeOutRight
            | Self::SlideOutDown
            | Self::SlideOutUp
            | Self::ZoomOut
            | Self::PopOut => MotionKind::Exit,
            Self::Shake
            | Self::HeadShake
            | Self::Wiggle
            | Self::Pulse
            | Self::Heartbeat
            | Self::Jump
            | Self::Flash
            | Self::Tada => MotionKind::Attention,
            Self::Spin | Self::Float | Self::Breathe | Self::Sway | Self::Bob | Self::Glow => {
                MotionKind::Loop
            }
        }
    }

    /// Returns a human-readable camelCase name for this preset.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::FadeIn => "fadeIn",
            Self::FadeInUp => "fadeInUp",
            Self::FadeInDown => "fadeInDown",
            Self::FadeInLeft => "fadeInLeft",
            Self::FadeInRight => "fadeInRight",
            Self::SlideInUp => "slideInUp",
            Self::SlideInDown => "slideInDown",
            Self::SlideInLeft => "slideInLeft",
            Self::SlideInRight => "slideInRight",
            Self::ZoomIn => "zoomIn",
            Self::PopIn => "popIn",
            Self::BounceIn => "bounceIn",
            Self::FadeOut => "fadeOut",
            Self::FadeOutUp => "fadeOutUp",
            Self::FadeOutDown => "fadeOutDown",
            Self::FadeOutLeft => "fadeOutLeft",
            Self::FadeOutRight => "fadeOutRight",
            Self::SlideOutDown => "slideOutDown",
            Self::SlideOutUp => "slideOutUp",
            Self::ZoomOut => "zoomOut",
            Self::PopOut => "popOut",
            Self::Shake => "shake",
            Self::HeadShake => "headShake",
            Self::Wiggle => "wiggle",
            Self::Pulse => "pulse",
            Self::Heartbeat => "heartbeat",
            Self::Jump => "jump",
            Self::Flash => "flash",
            Self::Tada => "tada",
            Self::Spin => "spin",
            Self::Float => "float",
            Self::Breathe => "breathe",
            Self::Sway => "sway",
            Self::Bob => "bob",
            Self::Glow => "glow",
        }
    }

    /// Builds the allocation-free [`MotionSpec`] for this preset.
    #[must_use]
    pub fn spec(self) -> MotionSpec {
        let id = MotionTransform::IDENTITY;
        let kf = |frames: &[(f32, MotionTransform)]| {
            let mut out = Keyframes::new();
            for &(o, t) in frames {
                out = out.push(Keyframe::at(o, t));
            }
            out
        };

        match self {
            // --- Enter ---
            Self::FadeIn => MotionSpec::new(
                kf(&[(0.0, id.with_opacity(0.0)), (1.0, id)]),
                KeyframeTiming::ms(260.0).ease(Easing::EaseOut),
            ),
            Self::FadeInUp => MotionSpec::new(
                kf(&[
                    (0.0, id.with_opacity(0.0).with_offset(0.0, 20.0)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(400.0).ease(Easing::EASE_OUT_EXPO),
            ),
            Self::FadeInDown => MotionSpec::new(
                kf(&[
                    (0.0, id.with_opacity(0.0).with_offset(0.0, -20.0)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(400.0).ease(Easing::EASE_OUT_EXPO),
            ),
            Self::FadeInLeft => MotionSpec::new(
                kf(&[
                    (0.0, id.with_opacity(0.0).with_offset(-24.0, 0.0)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(400.0).ease(Easing::EASE_OUT_EXPO),
            ),
            Self::FadeInRight => MotionSpec::new(
                kf(&[
                    (0.0, id.with_opacity(0.0).with_offset(24.0, 0.0)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(400.0).ease(Easing::EASE_OUT_EXPO),
            ),
            Self::SlideInUp => MotionSpec::new(
                kf(&[(0.0, id.with_offset(0.0, 48.0)), (1.0, id)]),
                KeyframeTiming::ms(380.0).ease(Easing::EASE_OUT_EXPO),
            ),
            Self::SlideInDown => MotionSpec::new(
                kf(&[(0.0, id.with_offset(0.0, -48.0)), (1.0, id)]),
                KeyframeTiming::ms(380.0).ease(Easing::EASE_OUT_EXPO),
            ),
            Self::SlideInLeft => MotionSpec::new(
                kf(&[(0.0, id.with_offset(-48.0, 0.0)), (1.0, id)]),
                KeyframeTiming::ms(380.0).ease(Easing::EASE_OUT_EXPO),
            ),
            Self::SlideInRight => MotionSpec::new(
                kf(&[(0.0, id.with_offset(48.0, 0.0)), (1.0, id)]),
                KeyframeTiming::ms(380.0).ease(Easing::EASE_OUT_EXPO),
            ),
            Self::ZoomIn => MotionSpec::new(
                kf(&[(0.0, id.with_opacity(0.0).with_scale(0.9)), (1.0, id)]),
                KeyframeTiming::ms(320.0).ease(Easing::EASE_OUT_EXPO),
            ),
            Self::PopIn => MotionSpec::new(
                kf(&[
                    (0.0, id.with_opacity(0.0).with_scale(0.55)),
                    (0.5, id.with_opacity(1.0).with_scale(1.04)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(420.0).ease(Easing::EASE_OUT_BACK),
            ),
            Self::BounceIn => MotionSpec::new(
                kf(&[
                    (0.0, id.with_opacity(0.0).with_scale(0.35)),
                    (0.25, id.with_opacity(0.8).with_scale(1.08)),
                    (0.5, id.with_opacity(1.0).with_scale(0.94)),
                    (0.75, id.with_scale(1.02)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(600.0).ease(Easing::CubicBezier(0.215, 0.61, 0.355, 1.0)),
            ),

            // --- Exit ---
            Self::FadeOut => MotionSpec::new(
                kf(&[(0.0, id), (1.0, id.with_opacity(0.0))]),
                KeyframeTiming::ms(200.0).ease(Easing::EaseIn),
            ),
            Self::FadeOutUp => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (1.0, id.with_opacity(0.0).with_offset(0.0, -16.0)),
                ]),
                KeyframeTiming::ms(260.0).ease(Easing::EASE_IN_QUART),
            ),
            Self::FadeOutDown => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (1.0, id.with_opacity(0.0).with_offset(0.0, 16.0)),
                ]),
                KeyframeTiming::ms(260.0).ease(Easing::EASE_IN_QUART),
            ),
            Self::FadeOutLeft => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (1.0, id.with_opacity(0.0).with_offset(-24.0, 0.0)),
                ]),
                KeyframeTiming::ms(260.0).ease(Easing::EASE_IN_QUART),
            ),
            Self::FadeOutRight => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (1.0, id.with_opacity(0.0).with_offset(24.0, 0.0)),
                ]),
                KeyframeTiming::ms(260.0).ease(Easing::EASE_IN_QUART),
            ),
            Self::SlideOutDown => MotionSpec::new(
                kf(&[(0.0, id), (1.0, id.with_offset(0.0, 48.0))]),
                KeyframeTiming::ms(280.0).ease(Easing::EASE_IN_QUART),
            ),
            Self::SlideOutUp => MotionSpec::new(
                kf(&[(0.0, id), (1.0, id.with_offset(0.0, -48.0))]),
                KeyframeTiming::ms(280.0).ease(Easing::EASE_IN_QUART),
            ),
            Self::ZoomOut => MotionSpec::new(
                kf(&[(0.0, id), (1.0, id.with_opacity(0.0).with_scale(0.9))]),
                KeyframeTiming::ms(220.0).ease(Easing::EASE_IN_QUART),
            ),
            Self::PopOut => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (0.3, id.with_scale(1.06)),
                    (1.0, id.with_opacity(0.0).with_scale(0.55)),
                ]),
                KeyframeTiming::ms(280.0).ease(Easing::EaseIn),
            ),

            // --- Attention ---
            Self::Shake => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (0.15, id.with_offset(-10.0, 0.0)),
                    (0.30, id.with_offset(10.0, 0.0)),
                    (0.45, id.with_offset(-8.0, 0.0)),
                    (0.60, id.with_offset(8.0, 0.0)),
                    (0.75, id.with_offset(-4.0, 0.0)),
                    (0.90, id.with_offset(2.0, 0.0)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(460.0).ease(Easing::EaseInOut),
            ),
            Self::HeadShake => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (0.15, id.with_offset(-6.0, 0.0).with_rotation(-6.0)),
                    (0.35, id.with_offset(5.0, 0.0).with_rotation(5.0)),
                    (0.55, id.with_offset(-3.0, 0.0).with_rotation(-3.0)),
                    (0.75, id.with_offset(2.0, 0.0).with_rotation(2.0)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(650.0).ease(Easing::EaseInOut),
            ),
            Self::Wiggle => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (0.2, id.with_rotation(-8.0)),
                    (0.4, id.with_rotation(8.0)),
                    (0.6, id.with_rotation(-5.0)),
                    (0.8, id.with_rotation(4.0)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(560.0).ease(Easing::EaseInOut),
            ),
            Self::Pulse => MotionSpec::new(
                kf(&[(0.0, id), (0.5, id.with_scale(1.07)), (1.0, id)]),
                KeyframeTiming::ms(480.0).ease(Easing::EASE_IN_OUT_SINE),
            ),
            Self::Heartbeat => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (0.14, id.with_scale(1.16)),
                    (0.28, id),
                    (0.42, id.with_scale(1.12)),
                    (0.70, id),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(850.0).ease(Easing::EaseInOut),
            ),
            Self::Jump => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (0.15, id.with_offset(0.0, 3.0).with_scale_xy(1.06, 0.94)),
                    (0.45, id.with_offset(0.0, -18.0).with_scale_xy(0.96, 1.05)),
                    (0.72, id.with_offset(0.0, 2.0).with_scale_xy(1.05, 0.95)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(640.0).ease(Easing::EaseInOut),
            ),
            Self::Flash => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (0.25, id.with_opacity(0.15)),
                    (0.50, id),
                    (0.75, id.with_opacity(0.15)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(720.0).ease(Easing::EaseInOut),
            ),
            Self::Tada => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (0.15, id.with_scale(0.92).with_rotation(-4.0)),
                    (0.35, id.with_scale(1.10).with_rotation(5.0)),
                    (0.55, id.with_scale(1.10).with_rotation(-5.0)),
                    (0.75, id.with_scale(1.06).with_rotation(3.0)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(820.0).ease(Easing::EaseInOut),
            ),

            // --- Loop ---
            Self::Spin => MotionSpec::new(
                kf(&[(0.0, id), (1.0, id.with_rotation(360.0))]),
                KeyframeTiming::ms(1000.0).ease(Easing::Linear).repeat_synced(),
            ),
            Self::Float => MotionSpec::new(
                kf(&[(0.0, id), (0.5, id.with_offset(0.0, -8.0)), (1.0, id)]),
                KeyframeTiming::ms(1600.0)
                    .ease(Easing::EASE_IN_OUT_SINE)
                    .repeat(Repeat::Infinite),
            ),
            Self::Breathe => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (0.5, id.with_opacity(0.65).with_scale(1.03)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(1800.0)
                    .ease(Easing::EASE_IN_OUT_SINE)
                    .repeat(Repeat::Infinite),
            ),
            Self::Sway => MotionSpec::new(
                kf(&[(0.0, id.with_rotation(-6.0)), (1.0, id.with_rotation(6.0))]),
                KeyframeTiming::ms(800.0)
                    .ease(Easing::EASE_IN_OUT_SINE)
                    .direction(PlaybackDirection::Alternate)
                    .infinite(),
            ),
            Self::Bob => MotionSpec::new(
                kf(&[(0.0, id), (0.5, id.with_offset(0.0, -10.0)), (1.0, id)]),
                KeyframeTiming::ms(1000.0).ease(Easing::EaseInOut).infinite(),
            ),
            Self::Glow => MotionSpec::new(
                kf(&[
                    (0.0, id.with_opacity(1.0)),
                    (0.5, id.with_opacity(0.45)),
                    (1.0, id.with_opacity(1.0)),
                ]),
                KeyframeTiming::ms(2000.0).ease(Easing::EASE_IN_OUT_SINE).repeat_synced(),
            ),
        }
    }
}

impl From<MotionPreset> for MotionSpec {
    fn from(preset: MotionPreset) -> Self {
        preset.spec()
    }
}
