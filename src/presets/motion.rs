//! 130+ ready-made data-driven [`MotionPreset`] animations across Enter, Exit,
//! Attention, and Loop categories.
//!
//! Every preset compiles to pure `Copy` stack keyframes (`<= 8` stops) with zero heap
//! allocations and can be played directly via [`crate::MotionUiExt::motion_preset`],
//! [`crate::MotionUiExt::motion_trigger`], or converted to a [`MotionSpec`] with
//! `.duration_ms(...)`, `.delay_ms(...)`, or `.spring(...)`.

use crate::animatable::MotionTransform;
use crate::easing::Easing;
use crate::keyframes::{Keyframe, KeyframeTiming, Keyframes};
use crate::preset::{MotionKind, MotionSpec};
use crate::spring::Spring;
use crate::tween::{PlaybackDirection, Repeat};

/// Thematic sub-group of a [`MotionPreset`] for discovery, galleries, and pickers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MotionGroup {
    /// Opacity and directional fade motions.
    Fade,
    /// Unfaded directional slide motions (sheets, drawers, toasts).
    Slide,
    /// Scale and zoom motions.
    Zoom,
    /// Overshooting "back" entrances and exits.
    Back,
    /// Damped elastic bounce motions.
    Bounce,
    /// Rotational entrances, exits, and rolling motions.
    Rotate,
    /// Expressive special motions (`LightSpeed`, `JackInTheBox`, `Hinge`, `Drop`, `Unfold`).
    Special,
    /// Horizontal/vertical shake and vibration attention motions.
    Shake,
    /// Squash-and-stretch elastic attention motions (`RubberBand`, `Jello`, `Squish`).
    Elastic,
    /// Emphasis attention motions (`Pulse`, `Heartbeat`, `Flash`, `Tada`, `Wiggle`).
    Emphasis,
    /// Continuous ambient loop motions (`Spin`, `Float`, `Breathe`, `Sway`, `Beacon`).
    Ambient,
}

impl MotionGroup {
    /// All preset groups in display order.
    pub const ALL: &[Self] = &[
        Self::Fade,
        Self::Slide,
        Self::Zoom,
        Self::Back,
        Self::Bounce,
        Self::Rotate,
        Self::Special,
        Self::Shake,
        Self::Elastic,
        Self::Emphasis,
        Self::Ambient,
    ];

    /// Human-readable display label for this group.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Fade => "Fade",
            Self::Slide => "Slide",
            Self::Zoom => "Zoom & Scale",
            Self::Back => "Back",
            Self::Bounce => "Bounce",
            Self::Rotate => "Rotate",
            Self::Special => "Special",
            Self::Shake => "Shake",
            Self::Elastic => "Elastic",
            Self::Emphasis => "Emphasis",
            Self::Ambient => "Ambient Loop",
        }
    }
}

/// 137 ready-made motion presets for CPUI containers, cards, dialogs, icons, and canvases.
///
/// Distances are in logical pixels sized for controls and cards. Every preset is
/// pure `Copy` data (`MotionPreset::spec`) with zero heap allocation.
///
/// Enabled by the `presets` Cargo feature (disabled by default).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum MotionPreset {
    // =========================================================================
    // Enter — Fade (13)
    // =========================================================================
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
    /// Fades in rising 96 px from far below (`520 ms`).
    FadeInUpBig,
    /// Fades in dropping 96 px from far above (`520 ms`).
    FadeInDownBig,
    /// Fades in from 96 px to the left (`520 ms`).
    FadeInLeftBig,
    /// Fades in from 96 px to the right (`520 ms`).
    FadeInRightBig,
    /// Fades in diagonally from top-left (`(-24, -24)`).
    FadeInTopLeft,
    /// Fades in diagonally from top-right (`(24, -24)`).
    FadeInTopRight,
    /// Fades in diagonally from bottom-left (`(-24, 24)`).
    FadeInBottomLeft,
    /// Fades in diagonally from bottom-right (`(24, 24)`).
    FadeInBottomRight,

    // =========================================================================
    // Enter — Slide (8)
    // =========================================================================
    /// Slides up 48 px unfaded (sheets, toasts, drawers).
    SlideInUp,
    /// Slides down 48 px unfaded.
    SlideInDown,
    /// Slides in 48 px from the left, unfaded.
    SlideInLeft,
    /// Slides in 48 px from the right, unfaded.
    SlideInRight,
    /// Slides up 140 px unfaded (full drawer / bottom sheet).
    SlideInUpBig,
    /// Slides down 140 px unfaded (top sheet / banner).
    SlideInDownBig,
    /// Slides in 140 px from the left, unfaded (left sidebar / drawer).
    SlideInLeftBig,
    /// Slides in 140 px from the right, unfaded (right drawer / page push).
    SlideInRightBig,

    // =========================================================================
    // Enter — Zoom & Scale (10)
    // =========================================================================
    /// Fades in while scaling from 90% to 100%.
    ZoomIn,
    /// Fades in scaling from 75% while rising 36 px.
    ZoomInUp,
    /// Fades in scaling from 75% while dropping 36 px.
    ZoomInDown,
    /// Fades in scaling from 75% from 36 px left.
    ZoomInLeft,
    /// Fades in scaling from 75% from 36 px right.
    ZoomInRight,
    /// Pops in from 55% past 100% and settles smoothly.
    PopIn,
    /// Physics-backed snappy spring pop-in (`Spring::bouncy()`).
    SpringPopIn,
    /// Subtle scale-in from 95% with crisp deceleration (dialogs / cards).
    ScaleInCenter,
    /// Expands horizontally from `scale_x: 0.2 -> 1.0`.
    ExpandInX,
    /// Expands vertically from `scale_y: 0.2 -> 1.0`.
    ExpandInY,

    // =========================================================================
    // Enter — Back (4)
    // =========================================================================
    /// Rises from below at reduced scale, overshoots, then snaps to 100%.
    BackInUp,
    /// Drops from above at reduced scale, overshoots, then snaps to 100%.
    BackInDown,
    /// Enters from the left at reduced scale with overshoot.
    BackInLeft,
    /// Enters from the right at reduced scale with overshoot.
    BackInRight,

    // =========================================================================
    // Enter — Bounce (5)
    // =========================================================================
    /// Bounces in from 35% scale with damped overshoot.
    BounceIn,
    /// Bounces up from below with landing rebound.
    BounceInUp,
    /// Bounces down from above with landing rebound.
    BounceInDown,
    /// Bounces in from the left with horizontal rebound.
    BounceInLeft,
    /// Bounces in from the right with horizontal rebound.
    BounceInRight,

    // =========================================================================
    // Enter — Rotate (5)
    // =========================================================================
    /// Rotates in clockwise (`-180° -> 0°`) while fading in.
    RotateIn,
    /// Swings down from top-left (`-45° -> 0°`).
    RotateInDownLeft,
    /// Swings down from top-right (`45° -> 0°`).
    RotateInDownRight,
    /// Swings up from bottom-left (`45° -> 0°`).
    RotateInUpLeft,
    /// Swings up from bottom-right (`-45° -> 0°`).
    RotateInUpRight,

    // =========================================================================
    // Enter — Special (6)
    // =========================================================================
    /// Rolls in from the left while rotating `-120° -> 0°`.
    RollIn,
    /// Playful jack-in-the-box spring pop with tilt.
    JackInTheBox,
    /// Fast entrance from the left with lean-and-brake settle.
    LightSpeedInLeft,
    /// Fast entrance from the right with lean-and-brake settle.
    LightSpeedInRight,
    /// Drops from above with squash-and-stretch landing impact.
    DropIn,
    /// Unfolds from flattened vertical squash (`scale_x: 0.85, scale_y: 0.1 -> 1.0`).
    UnfoldIn,

    // =========================================================================
    // Exit — Fade (13)
    // =========================================================================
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
    /// Fades out rising 96 px upward (`340 ms`).
    FadeOutUpBig,
    /// Fades out dropping 96 px downward (`340 ms`).
    FadeOutDownBig,
    /// Fades out sliding 96 px left (`340 ms`).
    FadeOutLeftBig,
    /// Fades out sliding 96 px right (`340 ms`).
    FadeOutRightBig,
    /// Fades out diagonally toward top-left.
    FadeOutTopLeft,
    /// Fades out diagonally toward top-right.
    FadeOutTopRight,
    /// Fades out diagonally toward bottom-left.
    FadeOutBottomLeft,
    /// Fades out diagonally toward bottom-right.
    FadeOutBottomRight,

    // =========================================================================
    // Exit — Slide (4)
    // =========================================================================
    /// Slides up 48 px unfaded.
    SlideOutUp,
    /// Slides down 48 px unfaded.
    SlideOutDown,
    /// Slides left 48 px unfaded.
    SlideOutLeft,
    /// Slides right 48 px unfaded.
    SlideOutRight,

    // =========================================================================
    // Exit — Zoom & Scale (9)
    // =========================================================================
    /// Fades out while shrinking to 90%.
    ZoomOut,
    /// Shrinks to 75% while rising 36 px and fading out.
    ZoomOutUp,
    /// Shrinks to 75% while dropping 36 px and fading out.
    ZoomOutDown,
    /// Shrinks to 75% sliding 36 px left and fading out.
    ZoomOutLeft,
    /// Shrinks to 75% sliding 36 px right and fading out.
    ZoomOutRight,
    /// Swells slightly then shrinks away.
    PopOut,
    /// Smoothly shrinks to 30% while fading out.
    ShrinkOut,
    /// Collapses horizontally (`scale_x: 1.0 -> 0.15`).
    CollapseOutX,
    /// Collapses vertically (`scale_y: 1.0 -> 0.15`).
    CollapseOutY,

    // =========================================================================
    // Exit — Back (4)
    // =========================================================================
    /// Recedes slightly then shoots upward off screen.
    BackOutUp,
    /// Recedes slightly then drops downward off screen.
    BackOutDown,
    /// Recedes slightly then shoots left off screen.
    BackOutLeft,
    /// Recedes slightly then shoots right off screen.
    BackOutRight,

    // =========================================================================
    // Exit — Bounce (5)
    // =========================================================================
    /// Pulses up slightly then shrinks rapidly out.
    BounceOut,
    /// Anticipates downward then bounces up and out.
    BounceOutUp,
    /// Anticipates upward then bounces down and out.
    BounceOutDown,
    /// Anticipates right then bounces left and out.
    BounceOutLeft,
    /// Anticipates left then bounces right and out.
    BounceOutRight,

    // =========================================================================
    // Exit — Rotate (4)
    // =========================================================================
    /// Rotates out clockwise (`0° -> 180°`) while fading out.
    RotateOut,
    /// Swings down and left (`0° -> 45°`) while fading out.
    RotateOutDownLeft,
    /// Swings down and right (`0° -> -45°`) while fading out.
    RotateOutDownRight,
    /// Rolls out to the right while rotating `0° -> 120°`.
    RollOut,

    // =========================================================================
    // Exit — Special (4)
    // =========================================================================
    /// Fast exit accelerating to the left.
    LightSpeedOutLeft,
    /// Fast exit accelerating to the right.
    LightSpeedOutRight,
    /// Dramatic hinge swing and fall away.
    Hinge,
    /// Drops straight down with gravity acceleration and fade.
    DropOut,

    // =========================================================================
    // Attention — Shake (5)
    // =========================================================================
    /// Shakes horizontally (wrong password / invalid field).
    Shake,
    /// Stronger wide horizontal shake (`±12 px`).
    ShakeX,
    /// Vertical shake (`±8 px`).
    ShakeY,
    /// Gentler horizontal head shake with slight tilt.
    HeadShake,
    /// Rapid subtle high-frequency buzz vibration (`±3 px`).
    Vibrate,

    // =========================================================================
    // Attention — Elastic (4)
    // =========================================================================
    /// Classic Animate.css rubber-band horizontal/vertical stretch & rebound.
    RubberBand,
    /// Jello-like damped alternating squash-stretch wobble.
    Jello,
    /// Quick playful vertical squish and recovery.
    Squish,
    /// Crisp micro-tap jelly feedback (`scale: 1 -> 0.92 -> 1.05 -> 1`).
    JellyTap,

    // =========================================================================
    // Attention — Emphasis (15)
    // =========================================================================
    /// Multi-peak vertical bounce in place.
    Bounce,
    /// Hops upward and lands with subtle squash.
    Jump,
    /// Small light double hop.
    Hop,
    /// Soft scale emphasis (`1.0 -> 1.07 -> 1.0`).
    Pulse,
    /// Double heartbeat scale pulse (like / favorite).
    Heartbeat,
    /// Deeper rhythmic scale throb (`1.0 -> 1.14 -> 0.97 -> 1.0`).
    Throb,
    /// Quick outward scale burst + opacity dip, snapping back to rest.
    Ping,
    /// Blinks opacity out and back twice.
    Flash,
    /// Single crisp opacity blink.
    Blink,
    /// Rotates back and forth playfully (icons / badges).
    Wiggle,
    /// Wide lateral wobble combining horizontal offset and rotation.
    Wobble,
    /// Top-hinged pendulum swing settling to rest.
    Swing,
    /// Shrinks, then grows with celebratory wiggle.
    Tada,
    /// Quick affirmative vertical nod.
    Nod,
    /// Notification bell ring burst (rapid decaying tilt + lift).
    BellRing,

    // =========================================================================
    // Loop — Ambient (19)
    // =========================================================================
    /// Continuous 360° clockwise rotation (1000 ms, linear, synced).
    Spin,
    /// Continuous 360° counter-clockwise rotation (1000 ms, linear, synced).
    SpinReverse,
    /// Slow 360° clockwise rotation (3000 ms, linear, synced).
    SpinSlow,
    /// Fast 360° clockwise rotation (550 ms, linear, synced).
    SpinFast,
    /// Smooth eased 360° spin with brief acceleration/deceleration per turn.
    PulseSpin,
    /// Gentle vertical floating up and down (1600 ms, infinite).
    Float,
    /// Ultra-subtle slow vertical float (`-4 px`, 2800 ms, synced).
    FloatGentle,
    /// Bouncing ball bob (`-10 px`, 1000 ms, infinite).
    Bob,
    /// Smooth diamond figure-orbit hover motion (`±5 px`, 2400 ms).
    OrbitBob,
    /// Soft breathing opacity & subtle scale (1800 ms, infinite).
    Breathe,
    /// Pulsing glow opacity (2000 ms, synced).
    Glow,
    /// Skeleton-friendly soft opacity shimmer pulse (`0.4..=1.0`, 1500 ms, synced).
    ShimmerPulse,
    /// Beacon attention pulse: gentle swell + opacity dip (1600 ms, synced).
    Beacon,
    /// Gentle pendulum sway (`-6°..=6°`, alternating, infinite).
    Sway,
    /// Wider relaxed pendulum swing (`-14°..=14°`, alternating, infinite).
    Pendulum,
    /// Friendly waving tilt loop (`-10°..=12°`, 1200 ms).
    Wave,
    /// Subtle horizontal drift back and forth (`±6 px`, 2200 ms).
    DriftX,
    /// Subtle vertical drift back and forth (`±6 px`, 2200 ms).
    DriftY,
    /// Continuous double-beat heartbeat loop (1400 ms, synced).
    HeartbeatLoop,
}

impl MotionPreset {
    /// Every built-in [`MotionPreset`] (137 total).
    pub const ALL: &[Self] = &[
        // Enter — Fade (13)
        Self::FadeIn,
        Self::FadeInUp,
        Self::FadeInDown,
        Self::FadeInLeft,
        Self::FadeInRight,
        Self::FadeInUpBig,
        Self::FadeInDownBig,
        Self::FadeInLeftBig,
        Self::FadeInRightBig,
        Self::FadeInTopLeft,
        Self::FadeInTopRight,
        Self::FadeInBottomLeft,
        Self::FadeInBottomRight,
        // Enter — Slide (8)
        Self::SlideInUp,
        Self::SlideInDown,
        Self::SlideInLeft,
        Self::SlideInRight,
        Self::SlideInUpBig,
        Self::SlideInDownBig,
        Self::SlideInLeftBig,
        Self::SlideInRightBig,
        // Enter — Zoom & Scale (10)
        Self::ZoomIn,
        Self::ZoomInUp,
        Self::ZoomInDown,
        Self::ZoomInLeft,
        Self::ZoomInRight,
        Self::PopIn,
        Self::SpringPopIn,
        Self::ScaleInCenter,
        Self::ExpandInX,
        Self::ExpandInY,
        // Enter — Back (4)
        Self::BackInUp,
        Self::BackInDown,
        Self::BackInLeft,
        Self::BackInRight,
        // Enter — Bounce (5)
        Self::BounceIn,
        Self::BounceInUp,
        Self::BounceInDown,
        Self::BounceInLeft,
        Self::BounceInRight,
        // Enter — Rotate (5)
        Self::RotateIn,
        Self::RotateInDownLeft,
        Self::RotateInDownRight,
        Self::RotateInUpLeft,
        Self::RotateInUpRight,
        // Enter — Special (6)
        Self::RollIn,
        Self::JackInTheBox,
        Self::LightSpeedInLeft,
        Self::LightSpeedInRight,
        Self::DropIn,
        Self::UnfoldIn,
        // Exit — Fade (13)
        Self::FadeOut,
        Self::FadeOutUp,
        Self::FadeOutDown,
        Self::FadeOutLeft,
        Self::FadeOutRight,
        Self::FadeOutUpBig,
        Self::FadeOutDownBig,
        Self::FadeOutLeftBig,
        Self::FadeOutRightBig,
        Self::FadeOutTopLeft,
        Self::FadeOutTopRight,
        Self::FadeOutBottomLeft,
        Self::FadeOutBottomRight,
        // Exit — Slide (4)
        Self::SlideOutUp,
        Self::SlideOutDown,
        Self::SlideOutLeft,
        Self::SlideOutRight,
        // Exit — Zoom & Scale (9)
        Self::ZoomOut,
        Self::ZoomOutUp,
        Self::ZoomOutDown,
        Self::ZoomOutLeft,
        Self::ZoomOutRight,
        Self::PopOut,
        Self::ShrinkOut,
        Self::CollapseOutX,
        Self::CollapseOutY,
        // Exit — Back (4)
        Self::BackOutUp,
        Self::BackOutDown,
        Self::BackOutLeft,
        Self::BackOutRight,
        // Exit — Bounce (5)
        Self::BounceOut,
        Self::BounceOutUp,
        Self::BounceOutDown,
        Self::BounceOutLeft,
        Self::BounceOutRight,
        // Exit — Rotate (4)
        Self::RotateOut,
        Self::RotateOutDownLeft,
        Self::RotateOutDownRight,
        Self::RollOut,
        // Exit — Special (4)
        Self::LightSpeedOutLeft,
        Self::LightSpeedOutRight,
        Self::Hinge,
        Self::DropOut,
        // Attention — Shake (5)
        Self::Shake,
        Self::ShakeX,
        Self::ShakeY,
        Self::HeadShake,
        Self::Vibrate,
        // Attention — Elastic (4)
        Self::RubberBand,
        Self::Jello,
        Self::Squish,
        Self::JellyTap,
        // Attention — Emphasis (15)
        Self::Bounce,
        Self::Jump,
        Self::Hop,
        Self::Pulse,
        Self::Heartbeat,
        Self::Throb,
        Self::Ping,
        Self::Flash,
        Self::Blink,
        Self::Wiggle,
        Self::Wobble,
        Self::Swing,
        Self::Tada,
        Self::Nod,
        Self::BellRing,
        // Loop — Ambient (19)
        Self::Spin,
        Self::SpinReverse,
        Self::SpinSlow,
        Self::SpinFast,
        Self::PulseSpin,
        Self::Float,
        Self::FloatGentle,
        Self::Bob,
        Self::OrbitBob,
        Self::Breathe,
        Self::Glow,
        Self::ShimmerPulse,
        Self::Beacon,
        Self::Sway,
        Self::Pendulum,
        Self::Wave,
        Self::DriftX,
        Self::DriftY,
        Self::HeartbeatLoop,
    ];

    /// Looks up a preset by its camelCase [`name`](Self::name) (case-insensitive).
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|p| p.name().eq_ignore_ascii_case(name))
    }

    /// Returns the category ([`MotionKind`]) of this preset.
    #[must_use]
    pub const fn kind(self) -> MotionKind {
        match self {
            Self::FadeIn
            | Self::FadeInUp
            | Self::FadeInDown
            | Self::FadeInLeft
            | Self::FadeInRight
            | Self::FadeInUpBig
            | Self::FadeInDownBig
            | Self::FadeInLeftBig
            | Self::FadeInRightBig
            | Self::FadeInTopLeft
            | Self::FadeInTopRight
            | Self::FadeInBottomLeft
            | Self::FadeInBottomRight
            | Self::SlideInUp
            | Self::SlideInDown
            | Self::SlideInLeft
            | Self::SlideInRight
            | Self::SlideInUpBig
            | Self::SlideInDownBig
            | Self::SlideInLeftBig
            | Self::SlideInRightBig
            | Self::ZoomIn
            | Self::ZoomInUp
            | Self::ZoomInDown
            | Self::ZoomInLeft
            | Self::ZoomInRight
            | Self::PopIn
            | Self::SpringPopIn
            | Self::ScaleInCenter
            | Self::ExpandInX
            | Self::ExpandInY
            | Self::BackInUp
            | Self::BackInDown
            | Self::BackInLeft
            | Self::BackInRight
            | Self::BounceIn
            | Self::BounceInUp
            | Self::BounceInDown
            | Self::BounceInLeft
            | Self::BounceInRight
            | Self::RotateIn
            | Self::RotateInDownLeft
            | Self::RotateInDownRight
            | Self::RotateInUpLeft
            | Self::RotateInUpRight
            | Self::RollIn
            | Self::JackInTheBox
            | Self::LightSpeedInLeft
            | Self::LightSpeedInRight
            | Self::DropIn
            | Self::UnfoldIn => MotionKind::Enter,

            Self::FadeOut
            | Self::FadeOutUp
            | Self::FadeOutDown
            | Self::FadeOutLeft
            | Self::FadeOutRight
            | Self::FadeOutUpBig
            | Self::FadeOutDownBig
            | Self::FadeOutLeftBig
            | Self::FadeOutRightBig
            | Self::FadeOutTopLeft
            | Self::FadeOutTopRight
            | Self::FadeOutBottomLeft
            | Self::FadeOutBottomRight
            | Self::SlideOutUp
            | Self::SlideOutDown
            | Self::SlideOutLeft
            | Self::SlideOutRight
            | Self::ZoomOut
            | Self::ZoomOutUp
            | Self::ZoomOutDown
            | Self::ZoomOutLeft
            | Self::ZoomOutRight
            | Self::PopOut
            | Self::ShrinkOut
            | Self::CollapseOutX
            | Self::CollapseOutY
            | Self::BackOutUp
            | Self::BackOutDown
            | Self::BackOutLeft
            | Self::BackOutRight
            | Self::BounceOut
            | Self::BounceOutUp
            | Self::BounceOutDown
            | Self::BounceOutLeft
            | Self::BounceOutRight
            | Self::RotateOut
            | Self::RotateOutDownLeft
            | Self::RotateOutDownRight
            | Self::RollOut
            | Self::LightSpeedOutLeft
            | Self::LightSpeedOutRight
            | Self::Hinge
            | Self::DropOut => MotionKind::Exit,

            Self::Shake
            | Self::ShakeX
            | Self::ShakeY
            | Self::HeadShake
            | Self::Vibrate
            | Self::RubberBand
            | Self::Jello
            | Self::Squish
            | Self::JellyTap
            | Self::Bounce
            | Self::Jump
            | Self::Hop
            | Self::Pulse
            | Self::Heartbeat
            | Self::Throb
            | Self::Ping
            | Self::Flash
            | Self::Blink
            | Self::Wiggle
            | Self::Wobble
            | Self::Swing
            | Self::Tada
            | Self::Nod
            | Self::BellRing => MotionKind::Attention,

            Self::Spin
            | Self::SpinReverse
            | Self::SpinSlow
            | Self::SpinFast
            | Self::PulseSpin
            | Self::Float
            | Self::FloatGentle
            | Self::Bob
            | Self::OrbitBob
            | Self::Breathe
            | Self::Glow
            | Self::ShimmerPulse
            | Self::Beacon
            | Self::Sway
            | Self::Pendulum
            | Self::Wave
            | Self::DriftX
            | Self::DriftY
            | Self::HeartbeatLoop => MotionKind::Loop,
        }
    }

    /// Returns the thematic [`MotionGroup`] of this preset.
    #[must_use]
    pub const fn group(self) -> MotionGroup {
        match self {
            Self::FadeIn
            | Self::FadeInUp
            | Self::FadeInDown
            | Self::FadeInLeft
            | Self::FadeInRight
            | Self::FadeInUpBig
            | Self::FadeInDownBig
            | Self::FadeInLeftBig
            | Self::FadeInRightBig
            | Self::FadeInTopLeft
            | Self::FadeInTopRight
            | Self::FadeInBottomLeft
            | Self::FadeInBottomRight
            | Self::FadeOut
            | Self::FadeOutUp
            | Self::FadeOutDown
            | Self::FadeOutLeft
            | Self::FadeOutRight
            | Self::FadeOutUpBig
            | Self::FadeOutDownBig
            | Self::FadeOutLeftBig
            | Self::FadeOutRightBig
            | Self::FadeOutTopLeft
            | Self::FadeOutTopRight
            | Self::FadeOutBottomLeft
            | Self::FadeOutBottomRight => MotionGroup::Fade,

            Self::SlideInUp
            | Self::SlideInDown
            | Self::SlideInLeft
            | Self::SlideInRight
            | Self::SlideInUpBig
            | Self::SlideInDownBig
            | Self::SlideInLeftBig
            | Self::SlideInRightBig
            | Self::SlideOutUp
            | Self::SlideOutDown
            | Self::SlideOutLeft
            | Self::SlideOutRight => MotionGroup::Slide,

            Self::ZoomIn
            | Self::ZoomInUp
            | Self::ZoomInDown
            | Self::ZoomInLeft
            | Self::ZoomInRight
            | Self::PopIn
            | Self::SpringPopIn
            | Self::ScaleInCenter
            | Self::ExpandInX
            | Self::ExpandInY
            | Self::ZoomOut
            | Self::ZoomOutUp
            | Self::ZoomOutDown
            | Self::ZoomOutLeft
            | Self::ZoomOutRight
            | Self::PopOut
            | Self::ShrinkOut
            | Self::CollapseOutX
            | Self::CollapseOutY => MotionGroup::Zoom,

            Self::BackInUp
            | Self::BackInDown
            | Self::BackInLeft
            | Self::BackInRight
            | Self::BackOutUp
            | Self::BackOutDown
            | Self::BackOutLeft
            | Self::BackOutRight => MotionGroup::Back,

            Self::BounceIn
            | Self::BounceInUp
            | Self::BounceInDown
            | Self::BounceInLeft
            | Self::BounceInRight
            | Self::BounceOut
            | Self::BounceOutUp
            | Self::BounceOutDown
            | Self::BounceOutLeft
            | Self::BounceOutRight => MotionGroup::Bounce,

            Self::RotateIn
            | Self::RotateInDownLeft
            | Self::RotateInDownRight
            | Self::RotateInUpLeft
            | Self::RotateInUpRight
            | Self::RollIn
            | Self::RotateOut
            | Self::RotateOutDownLeft
            | Self::RotateOutDownRight
            | Self::RollOut => MotionGroup::Rotate,

            Self::JackInTheBox
            | Self::LightSpeedInLeft
            | Self::LightSpeedInRight
            | Self::DropIn
            | Self::UnfoldIn
            | Self::LightSpeedOutLeft
            | Self::LightSpeedOutRight
            | Self::Hinge
            | Self::DropOut => MotionGroup::Special,

            Self::Shake | Self::ShakeX | Self::ShakeY | Self::HeadShake | Self::Vibrate => {
                MotionGroup::Shake
            }

            Self::RubberBand | Self::Jello | Self::Squish | Self::JellyTap => MotionGroup::Elastic,

            Self::Bounce
            | Self::Jump
            | Self::Hop
            | Self::Pulse
            | Self::Heartbeat
            | Self::Throb
            | Self::Ping
            | Self::Flash
            | Self::Blink
            | Self::Wiggle
            | Self::Wobble
            | Self::Swing
            | Self::Tada
            | Self::Nod
            | Self::BellRing => MotionGroup::Emphasis,

            Self::Spin
            | Self::SpinReverse
            | Self::SpinSlow
            | Self::SpinFast
            | Self::PulseSpin
            | Self::Float
            | Self::FloatGentle
            | Self::Bob
            | Self::OrbitBob
            | Self::Breathe
            | Self::Glow
            | Self::ShimmerPulse
            | Self::Beacon
            | Self::Sway
            | Self::Pendulum
            | Self::Wave
            | Self::DriftX
            | Self::DriftY
            | Self::HeartbeatLoop => MotionGroup::Ambient,
        }
    }

    /// Returns the natural inverse enter/exit partner for paired presets, when one exists.
    #[must_use]
    pub const fn reverse_pair(self) -> Option<Self> {
        Some(match self {
            Self::FadeIn => Self::FadeOut,
            Self::FadeOut => Self::FadeIn,
            Self::FadeInUp => Self::FadeOutDown,
            Self::FadeOutDown => Self::FadeInUp,
            Self::FadeInDown => Self::FadeOutUp,
            Self::FadeOutUp => Self::FadeInDown,
            Self::FadeInLeft => Self::FadeOutLeft,
            Self::FadeOutLeft => Self::FadeInLeft,
            Self::FadeInRight => Self::FadeOutRight,
            Self::FadeOutRight => Self::FadeInRight,
            Self::FadeInUpBig => Self::FadeOutDownBig,
            Self::FadeOutDownBig => Self::FadeInUpBig,
            Self::FadeInDownBig => Self::FadeOutUpBig,
            Self::FadeOutUpBig => Self::FadeInDownBig,
            Self::FadeInLeftBig => Self::FadeOutLeftBig,
            Self::FadeOutLeftBig => Self::FadeInLeftBig,
            Self::FadeInRightBig => Self::FadeOutRightBig,
            Self::FadeOutRightBig => Self::FadeInRightBig,
            Self::FadeInTopLeft => Self::FadeOutTopLeft,
            Self::FadeOutTopLeft => Self::FadeInTopLeft,
            Self::FadeInTopRight => Self::FadeOutTopRight,
            Self::FadeOutTopRight => Self::FadeInTopRight,
            Self::FadeInBottomLeft => Self::FadeOutBottomLeft,
            Self::FadeOutBottomLeft => Self::FadeInBottomLeft,
            Self::FadeInBottomRight => Self::FadeOutBottomRight,
            Self::FadeOutBottomRight => Self::FadeInBottomRight,
            Self::SlideInUp | Self::SlideInUpBig => Self::SlideOutDown,
            Self::SlideOutDown => Self::SlideInUp,
            Self::SlideInDown | Self::SlideInDownBig => Self::SlideOutUp,
            Self::SlideOutUp => Self::SlideInDown,
            Self::SlideInLeft | Self::SlideInLeftBig => Self::SlideOutLeft,
            Self::SlideOutLeft => Self::SlideInLeft,
            Self::SlideInRight | Self::SlideInRightBig => Self::SlideOutRight,
            Self::SlideOutRight => Self::SlideInRight,
            Self::ZoomIn | Self::ScaleInCenter => Self::ZoomOut,
            Self::ZoomOut => Self::ZoomIn,
            Self::ZoomInUp => Self::ZoomOutDown,
            Self::ZoomOutDown => Self::ZoomInUp,
            Self::ZoomInDown => Self::ZoomOutUp,
            Self::ZoomOutUp => Self::ZoomInDown,
            Self::ZoomInLeft => Self::ZoomOutLeft,
            Self::ZoomOutLeft => Self::ZoomInLeft,
            Self::ZoomInRight => Self::ZoomOutRight,
            Self::ZoomOutRight => Self::ZoomInRight,
            Self::PopIn | Self::SpringPopIn => Self::PopOut,
            Self::PopOut => Self::PopIn,
            Self::ExpandInX => Self::CollapseOutX,
            Self::CollapseOutX => Self::ExpandInX,
            Self::ExpandInY => Self::CollapseOutY,
            Self::CollapseOutY => Self::ExpandInY,
            Self::BackInUp => Self::BackOutDown,
            Self::BackOutDown => Self::BackInUp,
            Self::BackInDown => Self::BackOutUp,
            Self::BackOutUp => Self::BackInDown,
            Self::BackInLeft => Self::BackOutLeft,
            Self::BackOutLeft => Self::BackInLeft,
            Self::BackInRight => Self::BackOutRight,
            Self::BackOutRight => Self::BackInRight,
            Self::BounceIn => Self::BounceOut,
            Self::BounceOut => Self::BounceIn,
            Self::BounceInUp => Self::BounceOutDown,
            Self::BounceOutDown => Self::BounceInUp,
            Self::BounceInDown => Self::BounceOutUp,
            Self::BounceOutUp => Self::BounceInDown,
            Self::BounceInLeft => Self::BounceOutLeft,
            Self::BounceOutLeft => Self::BounceInLeft,
            Self::BounceInRight => Self::BounceOutRight,
            Self::BounceOutRight => Self::BounceInRight,
            Self::RotateIn => Self::RotateOut,
            Self::RotateOut => Self::RotateIn,
            Self::RotateInDownLeft => Self::RotateOutDownLeft,
            Self::RotateOutDownLeft => Self::RotateInDownLeft,
            Self::RotateInDownRight => Self::RotateOutDownRight,
            Self::RotateOutDownRight => Self::RotateInDownRight,
            Self::RollIn => Self::RollOut,
            Self::RollOut => Self::RollIn,
            Self::LightSpeedInLeft => Self::LightSpeedOutLeft,
            Self::LightSpeedOutLeft => Self::LightSpeedInLeft,
            Self::LightSpeedInRight => Self::LightSpeedOutRight,
            Self::LightSpeedOutRight => Self::LightSpeedInRight,
            Self::DropIn => Self::DropOut,
            Self::DropOut => Self::DropIn,
            _ => return None,
        })
    }

    /// Returns a human-readable camelCase name for this preset.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            // Enter — Fade
            Self::FadeIn => "fadeIn",
            Self::FadeInUp => "fadeInUp",
            Self::FadeInDown => "fadeInDown",
            Self::FadeInLeft => "fadeInLeft",
            Self::FadeInRight => "fadeInRight",
            Self::FadeInUpBig => "fadeInUpBig",
            Self::FadeInDownBig => "fadeInDownBig",
            Self::FadeInLeftBig => "fadeInLeftBig",
            Self::FadeInRightBig => "fadeInRightBig",
            Self::FadeInTopLeft => "fadeInTopLeft",
            Self::FadeInTopRight => "fadeInTopRight",
            Self::FadeInBottomLeft => "fadeInBottomLeft",
            Self::FadeInBottomRight => "fadeInBottomRight",
            // Enter — Slide
            Self::SlideInUp => "slideInUp",
            Self::SlideInDown => "slideInDown",
            Self::SlideInLeft => "slideInLeft",
            Self::SlideInRight => "slideInRight",
            Self::SlideInUpBig => "slideInUpBig",
            Self::SlideInDownBig => "slideInDownBig",
            Self::SlideInLeftBig => "slideInLeftBig",
            Self::SlideInRightBig => "slideInRightBig",
            // Enter — Zoom & Scale
            Self::ZoomIn => "zoomIn",
            Self::ZoomInUp => "zoomInUp",
            Self::ZoomInDown => "zoomInDown",
            Self::ZoomInLeft => "zoomInLeft",
            Self::ZoomInRight => "zoomInRight",
            Self::PopIn => "popIn",
            Self::SpringPopIn => "springPopIn",
            Self::ScaleInCenter => "scaleInCenter",
            Self::ExpandInX => "expandInX",
            Self::ExpandInY => "expandInY",
            // Enter — Back
            Self::BackInUp => "backInUp",
            Self::BackInDown => "backInDown",
            Self::BackInLeft => "backInLeft",
            Self::BackInRight => "backInRight",
            // Enter — Bounce
            Self::BounceIn => "bounceIn",
            Self::BounceInUp => "bounceInUp",
            Self::BounceInDown => "bounceInDown",
            Self::BounceInLeft => "bounceInLeft",
            Self::BounceInRight => "bounceInRight",
            // Enter — Rotate
            Self::RotateIn => "rotateIn",
            Self::RotateInDownLeft => "rotateInDownLeft",
            Self::RotateInDownRight => "rotateInDownRight",
            Self::RotateInUpLeft => "rotateInUpLeft",
            Self::RotateInUpRight => "rotateInUpRight",
            // Enter — Special
            Self::RollIn => "rollIn",
            Self::JackInTheBox => "jackInTheBox",
            Self::LightSpeedInLeft => "lightSpeedInLeft",
            Self::LightSpeedInRight => "lightSpeedInRight",
            Self::DropIn => "dropIn",
            Self::UnfoldIn => "unfoldIn",
            // Exit — Fade
            Self::FadeOut => "fadeOut",
            Self::FadeOutUp => "fadeOutUp",
            Self::FadeOutDown => "fadeOutDown",
            Self::FadeOutLeft => "fadeOutLeft",
            Self::FadeOutRight => "fadeOutRight",
            Self::FadeOutUpBig => "fadeOutUpBig",
            Self::FadeOutDownBig => "fadeOutDownBig",
            Self::FadeOutLeftBig => "fadeOutLeftBig",
            Self::FadeOutRightBig => "fadeOutRightBig",
            Self::FadeOutTopLeft => "fadeOutTopLeft",
            Self::FadeOutTopRight => "fadeOutTopRight",
            Self::FadeOutBottomLeft => "fadeOutBottomLeft",
            Self::FadeOutBottomRight => "fadeOutBottomRight",
            // Exit — Slide
            Self::SlideOutUp => "slideOutUp",
            Self::SlideOutDown => "slideOutDown",
            Self::SlideOutLeft => "slideOutLeft",
            Self::SlideOutRight => "slideOutRight",
            // Exit — Zoom & Scale
            Self::ZoomOut => "zoomOut",
            Self::ZoomOutUp => "zoomOutUp",
            Self::ZoomOutDown => "zoomOutDown",
            Self::ZoomOutLeft => "zoomOutLeft",
            Self::ZoomOutRight => "zoomOutRight",
            Self::PopOut => "popOut",
            Self::ShrinkOut => "shrinkOut",
            Self::CollapseOutX => "collapseOutX",
            Self::CollapseOutY => "collapseOutY",
            // Exit — Back
            Self::BackOutUp => "backOutUp",
            Self::BackOutDown => "backOutDown",
            Self::BackOutLeft => "backOutLeft",
            Self::BackOutRight => "backOutRight",
            // Exit — Bounce
            Self::BounceOut => "bounceOut",
            Self::BounceOutUp => "bounceOutUp",
            Self::BounceOutDown => "bounceOutDown",
            Self::BounceOutLeft => "bounceOutLeft",
            Self::BounceOutRight => "bounceOutRight",
            // Exit — Rotate
            Self::RotateOut => "rotateOut",
            Self::RotateOutDownLeft => "rotateOutDownLeft",
            Self::RotateOutDownRight => "rotateOutDownRight",
            Self::RollOut => "rollOut",
            // Exit — Special
            Self::LightSpeedOutLeft => "lightSpeedOutLeft",
            Self::LightSpeedOutRight => "lightSpeedOutRight",
            Self::Hinge => "hinge",
            Self::DropOut => "dropOut",
            // Attention — Shake
            Self::Shake => "shake",
            Self::ShakeX => "shakeX",
            Self::ShakeY => "shakeY",
            Self::HeadShake => "headShake",
            Self::Vibrate => "vibrate",
            // Attention — Elastic
            Self::RubberBand => "rubberBand",
            Self::Jello => "jello",
            Self::Squish => "squish",
            Self::JellyTap => "jellyTap",
            // Attention — Emphasis
            Self::Bounce => "bounce",
            Self::Jump => "jump",
            Self::Hop => "hop",
            Self::Pulse => "pulse",
            Self::Heartbeat => "heartbeat",
            Self::Throb => "throb",
            Self::Ping => "ping",
            Self::Flash => "flash",
            Self::Blink => "blink",
            Self::Wiggle => "wiggle",
            Self::Wobble => "wobble",
            Self::Swing => "swing",
            Self::Tada => "tada",
            Self::Nod => "nod",
            Self::BellRing => "bellRing",
            // Loop — Ambient
            Self::Spin => "spin",
            Self::SpinReverse => "spinReverse",
            Self::SpinSlow => "spinSlow",
            Self::SpinFast => "spinFast",
            Self::PulseSpin => "pulseSpin",
            Self::Float => "float",
            Self::FloatGentle => "floatGentle",
            Self::Bob => "bob",
            Self::OrbitBob => "orbitBob",
            Self::Breathe => "breathe",
            Self::Glow => "glow",
            Self::ShimmerPulse => "shimmerPulse",
            Self::Beacon => "beacon",
            Self::Sway => "sway",
            Self::Pendulum => "pendulum",
            Self::Wave => "wave",
            Self::DriftX => "driftX",
            Self::DriftY => "driftY",
            Self::HeartbeatLoop => "heartbeatLoop",
        }
    }

    /// Shorthand for `self.spec().duration_ms(ms)`.
    #[must_use]
    pub fn duration_ms(self, ms: f32) -> MotionSpec {
        self.spec().duration_ms(ms)
    }

    /// Shorthand for `self.spec().delay_ms(ms)`.
    #[must_use]
    pub fn delay_ms(self, ms: f32) -> MotionSpec {
        self.spec().delay_ms(ms)
    }

    /// Shorthand for `self.spec().with_spring(spring)`.
    #[must_use]
    pub fn with_spring(self, spring: Spring) -> MotionSpec {
        self.spec().with_spring(spring)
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
            // =================================================================
            // Enter — Fade
            // =================================================================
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
            Self::FadeInUpBig => MotionSpec::new(
                kf(&[
                    (0.0, id.with_opacity(0.0).with_offset(0.0, 96.0)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(520.0).ease(Easing::EASE_OUT_EXPO),
            ),
            Self::FadeInDownBig => MotionSpec::new(
                kf(&[
                    (0.0, id.with_opacity(0.0).with_offset(0.0, -96.0)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(520.0).ease(Easing::EASE_OUT_EXPO),
            ),
            Self::FadeInLeftBig => MotionSpec::new(
                kf(&[
                    (0.0, id.with_opacity(0.0).with_offset(-96.0, 0.0)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(520.0).ease(Easing::EASE_OUT_EXPO),
            ),
            Self::FadeInRightBig => MotionSpec::new(
                kf(&[
                    (0.0, id.with_opacity(0.0).with_offset(96.0, 0.0)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(520.0).ease(Easing::EASE_OUT_EXPO),
            ),
            Self::FadeInTopLeft => MotionSpec::new(
                kf(&[
                    (0.0, id.with_opacity(0.0).with_offset(-24.0, -24.0)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(420.0).ease(Easing::EASE_OUT_EXPO),
            ),
            Self::FadeInTopRight => MotionSpec::new(
                kf(&[
                    (0.0, id.with_opacity(0.0).with_offset(24.0, -24.0)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(420.0).ease(Easing::EASE_OUT_EXPO),
            ),
            Self::FadeInBottomLeft => MotionSpec::new(
                kf(&[
                    (0.0, id.with_opacity(0.0).with_offset(-24.0, 24.0)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(420.0).ease(Easing::EASE_OUT_EXPO),
            ),
            Self::FadeInBottomRight => MotionSpec::new(
                kf(&[
                    (0.0, id.with_opacity(0.0).with_offset(24.0, 24.0)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(420.0).ease(Easing::EASE_OUT_EXPO),
            ),

            // =================================================================
            // Enter — Slide
            // =================================================================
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
            Self::SlideInUpBig => MotionSpec::new(
                kf(&[(0.0, id.with_offset(0.0, 140.0)), (1.0, id)]),
                KeyframeTiming::ms(480.0).ease(Easing::EASE_OUT_EXPO),
            ),
            Self::SlideInDownBig => MotionSpec::new(
                kf(&[(0.0, id.with_offset(0.0, -140.0)), (1.0, id)]),
                KeyframeTiming::ms(480.0).ease(Easing::EASE_OUT_EXPO),
            ),
            Self::SlideInLeftBig => MotionSpec::new(
                kf(&[(0.0, id.with_offset(-140.0, 0.0)), (1.0, id)]),
                KeyframeTiming::ms(480.0).ease(Easing::EASE_OUT_EXPO),
            ),
            Self::SlideInRightBig => MotionSpec::new(
                kf(&[(0.0, id.with_offset(140.0, 0.0)), (1.0, id)]),
                KeyframeTiming::ms(480.0).ease(Easing::EASE_OUT_EXPO),
            ),

            // =================================================================
            // Enter — Zoom & Scale
            // =================================================================
            Self::ZoomIn => MotionSpec::new(
                kf(&[(0.0, id.with_opacity(0.0).with_scale(0.9)), (1.0, id)]),
                KeyframeTiming::ms(320.0).ease(Easing::EASE_OUT_EXPO),
            ),
            Self::ZoomInUp => MotionSpec::new(
                kf(&[
                    (
                        0.0,
                        id.with_opacity(0.0).with_scale(0.75).with_offset(0.0, 36.0),
                    ),
                    (
                        0.6,
                        id.with_opacity(1.0).with_scale(0.96).with_offset(0.0, -4.0),
                    ),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(440.0).ease(Easing::EASE_OUT_CUBIC),
            ),
            Self::ZoomInDown => MotionSpec::new(
                kf(&[
                    (
                        0.0,
                        id.with_opacity(0.0).with_scale(0.75).with_offset(0.0, -36.0),
                    ),
                    (
                        0.6,
                        id.with_opacity(1.0).with_scale(0.96).with_offset(0.0, 4.0),
                    ),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(440.0).ease(Easing::EASE_OUT_CUBIC),
            ),
            Self::ZoomInLeft => MotionSpec::new(
                kf(&[
                    (
                        0.0,
                        id.with_opacity(0.0).with_scale(0.75).with_offset(-36.0, 0.0),
                    ),
                    (
                        0.6,
                        id.with_opacity(1.0).with_scale(0.96).with_offset(4.0, 0.0),
                    ),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(440.0).ease(Easing::EASE_OUT_CUBIC),
            ),
            Self::ZoomInRight => MotionSpec::new(
                kf(&[
                    (
                        0.0,
                        id.with_opacity(0.0).with_scale(0.75).with_offset(36.0, 0.0),
                    ),
                    (
                        0.6,
                        id.with_opacity(1.0).with_scale(0.96).with_offset(-4.0, 0.0),
                    ),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(440.0).ease(Easing::EASE_OUT_CUBIC),
            ),
            Self::PopIn => MotionSpec::new(
                kf(&[
                    (0.0, id.with_opacity(0.0).with_scale(0.55)),
                    (0.55, id.with_opacity(1.0).with_scale(1.05)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(420.0).ease(Easing::EASE_OUT_BACK),
            ),
            Self::SpringPopIn => MotionSpec::new(
                kf(&[(0.0, id.with_opacity(0.0).with_scale(0.65)), (1.0, id)]),
                KeyframeTiming::ms(420.0).ease(Easing::EASE_OUT_BACK),
            )
            .with_spring(Spring::bouncy()),
            Self::ScaleInCenter => MotionSpec::new(
                kf(&[(0.0, id.with_opacity(0.0).with_scale(0.95)), (1.0, id)]),
                KeyframeTiming::ms(240.0).ease(Easing::EASE_OUT_CUBIC),
            ),
            Self::ExpandInX => MotionSpec::new(
                kf(&[
                    (0.0, id.with_opacity(0.0).with_scale_xy(0.2, 1.0)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(320.0).ease(Easing::EASE_OUT_EXPO),
            ),
            Self::ExpandInY => MotionSpec::new(
                kf(&[
                    (0.0, id.with_opacity(0.0).with_scale_xy(1.0, 0.2)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(320.0).ease(Easing::EASE_OUT_EXPO),
            ),

            // =================================================================
            // Enter — Back
            // =================================================================
            Self::BackInUp => MotionSpec::new(
                kf(&[
                    (
                        0.0,
                        id.with_opacity(0.0).with_scale(0.7).with_offset(0.0, 72.0),
                    ),
                    (
                        0.75,
                        id.with_opacity(0.9).with_scale(0.88).with_offset(0.0, -4.0),
                    ),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(520.0).ease(Easing::EASE_OUT_CUBIC),
            ),
            Self::BackInDown => MotionSpec::new(
                kf(&[
                    (
                        0.0,
                        id.with_opacity(0.0).with_scale(0.7).with_offset(0.0, -72.0),
                    ),
                    (
                        0.75,
                        id.with_opacity(0.9).with_scale(0.88).with_offset(0.0, 4.0),
                    ),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(520.0).ease(Easing::EASE_OUT_CUBIC),
            ),
            Self::BackInLeft => MotionSpec::new(
                kf(&[
                    (
                        0.0,
                        id.with_opacity(0.0).with_scale(0.7).with_offset(-84.0, 0.0),
                    ),
                    (
                        0.75,
                        id.with_opacity(0.9).with_scale(0.88).with_offset(4.0, 0.0),
                    ),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(520.0).ease(Easing::EASE_OUT_CUBIC),
            ),
            Self::BackInRight => MotionSpec::new(
                kf(&[
                    (
                        0.0,
                        id.with_opacity(0.0).with_scale(0.7).with_offset(84.0, 0.0),
                    ),
                    (
                        0.75,
                        id.with_opacity(0.9).with_scale(0.88).with_offset(-4.0, 0.0),
                    ),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(520.0).ease(Easing::EASE_OUT_CUBIC),
            ),

            // =================================================================
            // Enter — Bounce
            // =================================================================
            Self::BounceIn => MotionSpec::new(
                kf(&[
                    (0.0, id.with_opacity(0.0).with_scale(0.35)),
                    (0.25, id.with_opacity(0.85).with_scale(1.09)),
                    (0.5, id.with_opacity(1.0).with_scale(0.94)),
                    (0.75, id.with_scale(1.03)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(620.0).ease(Easing::CubicBezier(0.215, 0.61, 0.355, 1.0)),
            ),
            Self::BounceInUp => MotionSpec::new(
                kf(&[
                    (0.0, id.with_opacity(0.0).with_offset(0.0, 96.0)),
                    (0.55, id.with_opacity(1.0).with_offset(0.0, -14.0)),
                    (0.75, id.with_offset(0.0, 6.0)),
                    (0.90, id.with_offset(0.0, -3.0)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(640.0).ease(Easing::CubicBezier(0.215, 0.61, 0.355, 1.0)),
            ),
            Self::BounceInDown => MotionSpec::new(
                kf(&[
                    (0.0, id.with_opacity(0.0).with_offset(0.0, -96.0)),
                    (0.55, id.with_opacity(1.0).with_offset(0.0, 14.0)),
                    (0.75, id.with_offset(0.0, -6.0)),
                    (0.90, id.with_offset(0.0, 3.0)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(640.0).ease(Easing::CubicBezier(0.215, 0.61, 0.355, 1.0)),
            ),
            Self::BounceInLeft => MotionSpec::new(
                kf(&[
                    (0.0, id.with_opacity(0.0).with_offset(-96.0, 0.0)),
                    (0.55, id.with_opacity(1.0).with_offset(14.0, 0.0)),
                    (0.75, id.with_offset(-6.0, 0.0)),
                    (0.90, id.with_offset(3.0, 0.0)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(640.0).ease(Easing::CubicBezier(0.215, 0.61, 0.355, 1.0)),
            ),
            Self::BounceInRight => MotionSpec::new(
                kf(&[
                    (0.0, id.with_opacity(0.0).with_offset(96.0, 0.0)),
                    (0.55, id.with_opacity(1.0).with_offset(-14.0, 0.0)),
                    (0.75, id.with_offset(6.0, 0.0)),
                    (0.90, id.with_offset(-3.0, 0.0)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(640.0).ease(Easing::CubicBezier(0.215, 0.61, 0.355, 1.0)),
            ),

            // =================================================================
            // Enter — Rotate
            // =================================================================
            Self::RotateIn => MotionSpec::new(
                kf(&[(0.0, id.with_opacity(0.0).with_rotation(-180.0)), (1.0, id)]),
                KeyframeTiming::ms(520.0).ease(Easing::EASE_OUT_EXPO),
            ),
            Self::RotateInDownLeft => MotionSpec::new(
                kf(&[
                    (
                        0.0,
                        id.with_opacity(0.0).with_rotation(-45.0).with_offset(-16.0, -16.0),
                    ),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(460.0).ease(Easing::EASE_OUT_CUBIC),
            ),
            Self::RotateInDownRight => MotionSpec::new(
                kf(&[
                    (
                        0.0,
                        id.with_opacity(0.0).with_rotation(45.0).with_offset(16.0, -16.0),
                    ),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(460.0).ease(Easing::EASE_OUT_CUBIC),
            ),
            Self::RotateInUpLeft => MotionSpec::new(
                kf(&[
                    (
                        0.0,
                        id.with_opacity(0.0).with_rotation(45.0).with_offset(-16.0, 16.0),
                    ),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(460.0).ease(Easing::EASE_OUT_CUBIC),
            ),
            Self::RotateInUpRight => MotionSpec::new(
                kf(&[
                    (
                        0.0,
                        id.with_opacity(0.0).with_rotation(-45.0).with_offset(16.0, 16.0),
                    ),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(460.0).ease(Easing::EASE_OUT_CUBIC),
            ),

            // =================================================================
            // Enter — Special
            // =================================================================
            Self::RollIn => MotionSpec::new(
                kf(&[
                    (
                        0.0,
                        id.with_opacity(0.0).with_offset(-96.0, 0.0).with_rotation(-120.0),
                    ),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(580.0).ease(Easing::EASE_OUT_CUBIC),
            ),
            Self::JackInTheBox => MotionSpec::new(
                kf(&[
                    (
                        0.0,
                        id.with_opacity(0.0).with_scale(0.15).with_rotation(28.0),
                    ),
                    (
                        0.50,
                        id.with_opacity(1.0).with_scale(0.95).with_rotation(-10.0),
                    ),
                    (0.75, id.with_scale(1.04).with_rotation(3.0)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(620.0).ease(Easing::EASE_OUT_CUBIC),
            ),
            Self::LightSpeedInLeft => MotionSpec::new(
                kf(&[
                    (
                        0.0,
                        id.with_opacity(0.0)
                            .with_offset(-110.0, 0.0)
                            .with_scale_xy(1.18, 0.92)
                            .with_rotation(-12.0),
                    ),
                    (
                        0.60,
                        id.with_opacity(1.0)
                            .with_offset(10.0, 0.0)
                            .with_scale_xy(0.96, 1.02)
                            .with_rotation(6.0),
                    ),
                    (0.82, id.with_offset(-3.0, 0.0).with_rotation(-2.0)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(520.0).ease(Easing::EaseOut),
            ),
            Self::LightSpeedInRight => MotionSpec::new(
                kf(&[
                    (
                        0.0,
                        id.with_opacity(0.0)
                            .with_offset(110.0, 0.0)
                            .with_scale_xy(1.18, 0.92)
                            .with_rotation(12.0),
                    ),
                    (
                        0.60,
                        id.with_opacity(1.0)
                            .with_offset(-10.0, 0.0)
                            .with_scale_xy(0.96, 1.02)
                            .with_rotation(-6.0),
                    ),
                    (0.82, id.with_offset(3.0, 0.0).with_rotation(2.0)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(520.0).ease(Easing::EaseOut),
            ),
            Self::DropIn => MotionSpec::new(
                kf(&[
                    (
                        0.0,
                        id.with_opacity(0.0).with_offset(0.0, -56.0).with_scale_xy(0.94, 1.08),
                    ),
                    (
                        0.65,
                        id.with_opacity(1.0).with_offset(0.0, 4.0).with_scale_xy(1.07, 0.92),
                    ),
                    (0.85, id.with_offset(0.0, -2.0).with_scale_xy(0.98, 1.02)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(480.0).ease(Easing::EASE_OUT_CUBIC),
            ),
            Self::UnfoldIn => MotionSpec::new(
                kf(&[
                    (0.0, id.with_opacity(0.0).with_scale_xy(0.85, 0.12)),
                    (0.65, id.with_opacity(1.0).with_scale_xy(1.02, 1.03)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(420.0).ease(Easing::EASE_OUT_EXPO),
            ),

            // =================================================================
            // Exit — Fade
            // =================================================================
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
            Self::FadeOutUpBig => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (1.0, id.with_opacity(0.0).with_offset(0.0, -96.0)),
                ]),
                KeyframeTiming::ms(340.0).ease(Easing::EASE_IN_QUART),
            ),
            Self::FadeOutDownBig => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (1.0, id.with_opacity(0.0).with_offset(0.0, 96.0)),
                ]),
                KeyframeTiming::ms(340.0).ease(Easing::EASE_IN_QUART),
            ),
            Self::FadeOutLeftBig => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (1.0, id.with_opacity(0.0).with_offset(-96.0, 0.0)),
                ]),
                KeyframeTiming::ms(340.0).ease(Easing::EASE_IN_QUART),
            ),
            Self::FadeOutRightBig => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (1.0, id.with_opacity(0.0).with_offset(96.0, 0.0)),
                ]),
                KeyframeTiming::ms(340.0).ease(Easing::EASE_IN_QUART),
            ),
            Self::FadeOutTopLeft => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (1.0, id.with_opacity(0.0).with_offset(-24.0, -24.0)),
                ]),
                KeyframeTiming::ms(280.0).ease(Easing::EASE_IN_QUART),
            ),
            Self::FadeOutTopRight => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (1.0, id.with_opacity(0.0).with_offset(24.0, -24.0)),
                ]),
                KeyframeTiming::ms(280.0).ease(Easing::EASE_IN_QUART),
            ),
            Self::FadeOutBottomLeft => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (1.0, id.with_opacity(0.0).with_offset(-24.0, 24.0)),
                ]),
                KeyframeTiming::ms(280.0).ease(Easing::EASE_IN_QUART),
            ),
            Self::FadeOutBottomRight => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (1.0, id.with_opacity(0.0).with_offset(24.0, 24.0)),
                ]),
                KeyframeTiming::ms(280.0).ease(Easing::EASE_IN_QUART),
            ),

            // =================================================================
            // Exit — Slide
            // =================================================================
            Self::SlideOutUp => MotionSpec::new(
                kf(&[(0.0, id), (1.0, id.with_offset(0.0, -48.0))]),
                KeyframeTiming::ms(280.0).ease(Easing::EASE_IN_QUART),
            ),
            Self::SlideOutDown => MotionSpec::new(
                kf(&[(0.0, id), (1.0, id.with_offset(0.0, 48.0))]),
                KeyframeTiming::ms(280.0).ease(Easing::EASE_IN_QUART),
            ),
            Self::SlideOutLeft => MotionSpec::new(
                kf(&[(0.0, id), (1.0, id.with_offset(-48.0, 0.0))]),
                KeyframeTiming::ms(280.0).ease(Easing::EASE_IN_QUART),
            ),
            Self::SlideOutRight => MotionSpec::new(
                kf(&[(0.0, id), (1.0, id.with_offset(48.0, 0.0))]),
                KeyframeTiming::ms(280.0).ease(Easing::EASE_IN_QUART),
            ),

            // =================================================================
            // Exit — Zoom & Scale
            // =================================================================
            Self::ZoomOut => MotionSpec::new(
                kf(&[(0.0, id), (1.0, id.with_opacity(0.0).with_scale(0.9))]),
                KeyframeTiming::ms(220.0).ease(Easing::EASE_IN_QUART),
            ),
            Self::ZoomOutUp => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (0.35, id.with_scale(0.92).with_offset(0.0, 6.0)),
                    (
                        1.0,
                        id.with_opacity(0.0).with_scale(0.65).with_offset(0.0, -40.0),
                    ),
                ]),
                KeyframeTiming::ms(320.0).ease(Easing::EASE_IN_CUBIC),
            ),
            Self::ZoomOutDown => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (0.35, id.with_scale(0.92).with_offset(0.0, -6.0)),
                    (
                        1.0,
                        id.with_opacity(0.0).with_scale(0.65).with_offset(0.0, 40.0),
                    ),
                ]),
                KeyframeTiming::ms(320.0).ease(Easing::EASE_IN_CUBIC),
            ),
            Self::ZoomOutLeft => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (0.35, id.with_scale(0.92).with_offset(6.0, 0.0)),
                    (
                        1.0,
                        id.with_opacity(0.0).with_scale(0.65).with_offset(-40.0, 0.0),
                    ),
                ]),
                KeyframeTiming::ms(320.0).ease(Easing::EASE_IN_CUBIC),
            ),
            Self::ZoomOutRight => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (0.35, id.with_scale(0.92).with_offset(-6.0, 0.0)),
                    (
                        1.0,
                        id.with_opacity(0.0).with_scale(0.65).with_offset(40.0, 0.0),
                    ),
                ]),
                KeyframeTiming::ms(320.0).ease(Easing::EASE_IN_CUBIC),
            ),
            Self::PopOut => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (0.30, id.with_scale(1.06)),
                    (1.0, id.with_opacity(0.0).with_scale(0.55)),
                ]),
                KeyframeTiming::ms(280.0).ease(Easing::EaseIn),
            ),
            Self::ShrinkOut => MotionSpec::new(
                kf(&[(0.0, id), (1.0, id.with_opacity(0.0).with_scale(0.3))]),
                KeyframeTiming::ms(260.0).ease(Easing::EASE_IN_CUBIC),
            ),
            Self::CollapseOutX => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (1.0, id.with_opacity(0.0).with_scale_xy(0.15, 1.0)),
                ]),
                KeyframeTiming::ms(240.0).ease(Easing::EASE_IN_CUBIC),
            ),
            Self::CollapseOutY => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (1.0, id.with_opacity(0.0).with_scale_xy(1.0, 0.15)),
                ]),
                KeyframeTiming::ms(240.0).ease(Easing::EASE_IN_CUBIC),
            ),

            // =================================================================
            // Exit — Back
            // =================================================================
            Self::BackOutUp => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (
                        0.25,
                        id.with_opacity(0.85).with_scale(0.82).with_offset(0.0, 4.0),
                    ),
                    (
                        1.0,
                        id.with_opacity(0.0).with_scale(0.7).with_offset(0.0, -84.0),
                    ),
                ]),
                KeyframeTiming::ms(360.0).ease(Easing::EASE_IN_CUBIC),
            ),
            Self::BackOutDown => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (
                        0.25,
                        id.with_opacity(0.85).with_scale(0.82).with_offset(0.0, -4.0),
                    ),
                    (
                        1.0,
                        id.with_opacity(0.0).with_scale(0.7).with_offset(0.0, 84.0),
                    ),
                ]),
                KeyframeTiming::ms(360.0).ease(Easing::EASE_IN_CUBIC),
            ),
            Self::BackOutLeft => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (
                        0.25,
                        id.with_opacity(0.85).with_scale(0.82).with_offset(4.0, 0.0),
                    ),
                    (
                        1.0,
                        id.with_opacity(0.0).with_scale(0.7).with_offset(-84.0, 0.0),
                    ),
                ]),
                KeyframeTiming::ms(360.0).ease(Easing::EASE_IN_CUBIC),
            ),
            Self::BackOutRight => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (
                        0.25,
                        id.with_opacity(0.85).with_scale(0.82).with_offset(-4.0, 0.0),
                    ),
                    (
                        1.0,
                        id.with_opacity(0.0).with_scale(0.7).with_offset(84.0, 0.0),
                    ),
                ]),
                KeyframeTiming::ms(360.0).ease(Easing::EASE_IN_CUBIC),
            ),

            // =================================================================
            // Exit — Bounce
            // =================================================================
            Self::BounceOut => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (0.25, id.with_scale(0.92)),
                    (0.50, id.with_opacity(1.0).with_scale(1.08)),
                    (1.0, id.with_opacity(0.0).with_scale(0.3)),
                ]),
                KeyframeTiming::ms(460.0).ease(Easing::EaseInOut),
            ),
            Self::BounceOutUp => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (0.25, id.with_offset(0.0, 8.0)),
                    (0.45, id.with_opacity(1.0).with_offset(0.0, -14.0)),
                    (1.0, id.with_opacity(0.0).with_offset(0.0, -96.0)),
                ]),
                KeyframeTiming::ms(480.0).ease(Easing::EaseIn),
            ),
            Self::BounceOutDown => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (0.25, id.with_offset(0.0, -8.0)),
                    (0.45, id.with_opacity(1.0).with_offset(0.0, 14.0)),
                    (1.0, id.with_opacity(0.0).with_offset(0.0, 96.0)),
                ]),
                KeyframeTiming::ms(480.0).ease(Easing::EaseIn),
            ),
            Self::BounceOutLeft => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (0.25, id.with_offset(10.0, 0.0)),
                    (1.0, id.with_opacity(0.0).with_offset(-96.0, 0.0)),
                ]),
                KeyframeTiming::ms(440.0).ease(Easing::EaseIn),
            ),
            Self::BounceOutRight => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (0.25, id.with_offset(-10.0, 0.0)),
                    (1.0, id.with_opacity(0.0).with_offset(96.0, 0.0)),
                ]),
                KeyframeTiming::ms(440.0).ease(Easing::EaseIn),
            ),

            // =================================================================
            // Exit — Rotate
            // =================================================================
            Self::RotateOut => MotionSpec::new(
                kf(&[(0.0, id), (1.0, id.with_opacity(0.0).with_rotation(180.0))]),
                KeyframeTiming::ms(380.0).ease(Easing::EASE_IN_CUBIC),
            ),
            Self::RotateOutDownLeft => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (
                        1.0,
                        id.with_opacity(0.0).with_rotation(45.0).with_offset(-16.0, 16.0),
                    ),
                ]),
                KeyframeTiming::ms(340.0).ease(Easing::EASE_IN_CUBIC),
            ),
            Self::RotateOutDownRight => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (
                        1.0,
                        id.with_opacity(0.0).with_rotation(-45.0).with_offset(16.0, 16.0),
                    ),
                ]),
                KeyframeTiming::ms(340.0).ease(Easing::EASE_IN_CUBIC),
            ),
            Self::RollOut => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (
                        1.0,
                        id.with_opacity(0.0).with_offset(96.0, 0.0).with_rotation(120.0),
                    ),
                ]),
                KeyframeTiming::ms(420.0).ease(Easing::EASE_IN_CUBIC),
            ),

            // =================================================================
            // Exit — Special
            // =================================================================
            Self::LightSpeedOutLeft => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (
                        1.0,
                        id.with_opacity(0.0)
                            .with_offset(-110.0, 0.0)
                            .with_scale_xy(1.16, 0.92)
                            .with_rotation(-12.0),
                    ),
                ]),
                KeyframeTiming::ms(340.0).ease(Easing::EaseIn),
            ),
            Self::LightSpeedOutRight => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (
                        1.0,
                        id.with_opacity(0.0)
                            .with_offset(110.0, 0.0)
                            .with_scale_xy(1.16, 0.92)
                            .with_rotation(12.0),
                    ),
                ]),
                KeyframeTiming::ms(340.0).ease(Easing::EaseIn),
            ),
            Self::Hinge => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (0.25, id.with_rotation(55.0).with_offset(6.0, 12.0)),
                    (0.50, id.with_rotation(38.0).with_offset(4.0, 16.0)),
                    (0.72, id.with_rotation(68.0).with_offset(8.0, 24.0)),
                    (
                        1.0,
                        id.with_opacity(0.0).with_rotation(80.0).with_offset(12.0, 120.0),
                    ),
                ]),
                KeyframeTiming::ms(820.0).ease(Easing::EaseInOut),
            ),
            Self::DropOut => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (0.22, id.with_offset(0.0, -6.0).with_scale_xy(1.04, 0.96)),
                    (
                        1.0,
                        id.with_opacity(0.0).with_offset(0.0, 88.0).with_scale_xy(0.92, 1.1),
                    ),
                ]),
                KeyframeTiming::ms(380.0).ease(Easing::EASE_IN_CUBIC),
            ),

            // =================================================================
            // Attention — Shake
            // =================================================================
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
            Self::ShakeX => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (0.15, id.with_offset(-14.0, 0.0)),
                    (0.32, id.with_offset(14.0, 0.0)),
                    (0.50, id.with_offset(-10.0, 0.0)),
                    (0.68, id.with_offset(8.0, 0.0)),
                    (0.84, id.with_offset(-4.0, 0.0)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(560.0).ease(Easing::EaseInOut),
            ),
            Self::ShakeY => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (0.16, id.with_offset(0.0, -8.0)),
                    (0.34, id.with_offset(0.0, 8.0)),
                    (0.52, id.with_offset(0.0, -6.0)),
                    (0.70, id.with_offset(0.0, 5.0)),
                    (0.86, id.with_offset(0.0, -2.0)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(520.0).ease(Easing::EaseInOut),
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
            Self::Vibrate => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (0.14, id.with_offset(-3.0, 1.0)),
                    (0.28, id.with_offset(3.0, -1.0)),
                    (0.42, id.with_offset(-3.0, -1.0)),
                    (0.56, id.with_offset(3.0, 1.0)),
                    (0.72, id.with_offset(-2.0, 0.0)),
                    (0.86, id.with_offset(2.0, 0.0)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(320.0).ease(Easing::Linear),
            ),

            // =================================================================
            // Attention — Elastic
            // =================================================================
            Self::RubberBand => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (0.30, id.with_scale_xy(1.22, 0.78)),
                    (0.45, id.with_scale_xy(0.80, 1.20)),
                    (0.60, id.with_scale_xy(1.12, 0.88)),
                    (0.75, id.with_scale_xy(0.95, 1.05)),
                    (0.88, id.with_scale_xy(1.03, 0.97)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(760.0).ease(Easing::EaseInOut),
            ),
            Self::Jello => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (0.20, id.with_scale_xy(1.12, 0.90).with_rotation(-4.0)),
                    (0.38, id.with_scale_xy(0.90, 1.10).with_rotation(3.5)),
                    (0.55, id.with_scale_xy(1.06, 0.95).with_rotation(-2.2)),
                    (0.72, id.with_scale_xy(0.97, 1.04).with_rotation(1.2)),
                    (0.86, id.with_scale_xy(1.02, 0.99).with_rotation(-0.5)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(780.0).ease(Easing::EaseInOut),
            ),
            Self::Squish => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (0.30, id.with_scale_xy(1.14, 0.84).with_offset(0.0, 3.0)),
                    (0.65, id.with_scale_xy(0.95, 1.06).with_offset(0.0, -2.0)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(480.0).ease(Easing::EASE_OUT_CUBIC),
            ),
            Self::JellyTap => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (0.28, id.with_scale_xy(0.92, 0.92)),
                    (0.62, id.with_scale_xy(1.06, 1.04)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(320.0).ease(Easing::EASE_OUT_CUBIC),
            ),

            // =================================================================
            // Attention — Emphasis
            // =================================================================
            Self::Bounce => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (0.20, id.with_offset(0.0, -22.0).with_scale_xy(0.96, 1.06)),
                    (0.42, id.with_offset(0.0, 0.0).with_scale_xy(1.05, 0.95)),
                    (0.62, id.with_offset(0.0, -11.0).with_scale_xy(0.98, 1.03)),
                    (0.78, id.with_offset(0.0, 0.0)),
                    (0.90, id.with_offset(0.0, -4.0)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(780.0).ease(Easing::EaseInOut),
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
            Self::Hop => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (0.25, id.with_offset(0.0, -10.0)),
                    (0.50, id),
                    (0.75, id.with_offset(0.0, -6.0)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(520.0).ease(Easing::EaseInOut),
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
            Self::Throb => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (0.35, id.with_scale(1.14)),
                    (0.68, id.with_scale(0.96)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(560.0).ease(Easing::EASE_IN_OUT_SINE),
            ),
            Self::Ping => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (0.45, id.with_scale(1.22).with_opacity(0.45)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(520.0).ease(Easing::EASE_OUT_CUBIC),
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
            Self::Blink => MotionSpec::new(
                kf(&[(0.0, id), (0.45, id.with_opacity(0.15)), (1.0, id)]),
                KeyframeTiming::ms(340.0).ease(Easing::EaseInOut),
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
            Self::Wobble => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (0.16, id.with_offset(-14.0, 0.0).with_rotation(-5.0)),
                    (0.34, id.with_offset(12.0, 0.0).with_rotation(4.0)),
                    (0.52, id.with_offset(-9.0, 0.0).with_rotation(-3.0)),
                    (0.68, id.with_offset(6.0, 0.0).with_rotation(2.0)),
                    (0.84, id.with_offset(-3.0, 0.0).with_rotation(-1.0)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(760.0).ease(Easing::EaseInOut),
            ),
            Self::Swing => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (0.20, id.with_rotation(14.0)),
                    (0.40, id.with_rotation(-10.0)),
                    (0.60, id.with_rotation(6.0)),
                    (0.80, id.with_rotation(-3.0)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(760.0).ease(Easing::EaseInOut),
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
            Self::Nod => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (0.25, id.with_offset(0.0, 5.0)),
                    (0.50, id),
                    (0.75, id.with_offset(0.0, 3.0)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(420.0).ease(Easing::EaseInOut),
            ),
            Self::BellRing => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (0.12, id.with_rotation(16.0).with_offset(0.0, -2.0)),
                    (0.26, id.with_rotation(-14.0).with_offset(0.0, -2.0)),
                    (0.42, id.with_rotation(11.0).with_offset(0.0, -1.0)),
                    (0.58, id.with_rotation(-8.0)),
                    (0.74, id.with_rotation(5.0)),
                    (0.88, id.with_rotation(-2.0)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(760.0).ease(Easing::EaseInOut),
            ),

            // =================================================================
            // Loop — Ambient
            // =================================================================
            Self::Spin => MotionSpec::new(
                kf(&[(0.0, id), (1.0, id.with_rotation(360.0))]),
                KeyframeTiming::ms(1000.0).ease(Easing::Linear).repeat_synced(),
            ),
            Self::SpinReverse => MotionSpec::new(
                kf(&[(0.0, id), (1.0, id.with_rotation(-360.0))]),
                KeyframeTiming::ms(1000.0).ease(Easing::Linear).repeat_synced(),
            ),
            Self::SpinSlow => MotionSpec::new(
                kf(&[(0.0, id), (1.0, id.with_rotation(360.0))]),
                KeyframeTiming::ms(3000.0).ease(Easing::Linear).repeat_synced(),
            ),
            Self::SpinFast => MotionSpec::new(
                kf(&[(0.0, id), (1.0, id.with_rotation(360.0))]),
                KeyframeTiming::ms(550.0).ease(Easing::Linear).repeat_synced(),
            ),
            Self::PulseSpin => MotionSpec::new(
                kf(&[(0.0, id), (1.0, id.with_rotation(360.0))]),
                KeyframeTiming::ms(1200.0).ease(Easing::EASE_IN_OUT_CUBIC).repeat_synced(),
            ),
            Self::Float => MotionSpec::new(
                kf(&[(0.0, id), (0.5, id.with_offset(0.0, -8.0)), (1.0, id)]),
                KeyframeTiming::ms(1600.0)
                    .ease(Easing::EASE_IN_OUT_SINE)
                    .repeat(Repeat::Infinite),
            ),
            Self::FloatGentle => MotionSpec::new(
                kf(&[(0.0, id), (0.5, id.with_offset(0.0, -4.0)), (1.0, id)]),
                KeyframeTiming::ms(2800.0).ease(Easing::EASE_IN_OUT_SINE).repeat_synced(),
            ),
            Self::Bob => MotionSpec::new(
                kf(&[(0.0, id), (0.5, id.with_offset(0.0, -10.0)), (1.0, id)]),
                KeyframeTiming::ms(1000.0).ease(Easing::EaseInOut).infinite(),
            ),
            Self::OrbitBob => MotionSpec::new(
                kf(&[
                    (0.0, id.with_offset(0.0, -5.0)),
                    (0.25, id.with_offset(5.0, 0.0)),
                    (0.50, id.with_offset(0.0, 5.0)),
                    (0.75, id.with_offset(-5.0, 0.0)),
                    (1.0, id.with_offset(0.0, -5.0)),
                ]),
                KeyframeTiming::ms(2400.0).ease(Easing::EASE_IN_OUT_SINE).repeat_synced(),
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
            Self::Glow => MotionSpec::new(
                kf(&[
                    (0.0, id.with_opacity(1.0)),
                    (0.5, id.with_opacity(0.45)),
                    (1.0, id.with_opacity(1.0)),
                ]),
                KeyframeTiming::ms(2000.0).ease(Easing::EASE_IN_OUT_SINE).repeat_synced(),
            ),
            Self::ShimmerPulse => MotionSpec::new(
                kf(&[
                    (0.0, id.with_opacity(0.4)),
                    (0.5, id.with_opacity(1.0)),
                    (1.0, id.with_opacity(0.4)),
                ]),
                KeyframeTiming::ms(1500.0).ease(Easing::EASE_IN_OUT_SINE).repeat_synced(),
            ),
            Self::Beacon => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (0.5, id.with_scale(1.08).with_opacity(0.6)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(1600.0).ease(Easing::EASE_IN_OUT_SINE).repeat_synced(),
            ),
            Self::Sway => MotionSpec::new(
                kf(&[(0.0, id.with_rotation(-6.0)), (1.0, id.with_rotation(6.0))]),
                KeyframeTiming::ms(800.0)
                    .ease(Easing::EASE_IN_OUT_SINE)
                    .direction(PlaybackDirection::Alternate)
                    .infinite(),
            ),
            Self::Pendulum => MotionSpec::new(
                kf(&[
                    (0.0, id.with_rotation(-14.0)),
                    (1.0, id.with_rotation(14.0)),
                ]),
                KeyframeTiming::ms(1100.0)
                    .ease(Easing::EASE_IN_OUT_SINE)
                    .direction(PlaybackDirection::Alternate)
                    .infinite(),
            ),
            Self::Wave => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (0.25, id.with_rotation(14.0)),
                    (0.50, id.with_rotation(-8.0)),
                    (0.75, id.with_rotation(10.0)),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(1200.0).ease(Easing::EASE_IN_OUT_SINE).infinite(),
            ),
            Self::DriftX => MotionSpec::new(
                kf(&[
                    (0.0, id.with_offset(-6.0, 0.0)),
                    (1.0, id.with_offset(6.0, 0.0)),
                ]),
                KeyframeTiming::ms(1100.0)
                    .ease(Easing::EASE_IN_OUT_SINE)
                    .direction(PlaybackDirection::Alternate)
                    .infinite(),
            ),
            Self::DriftY => MotionSpec::new(
                kf(&[
                    (0.0, id.with_offset(0.0, -6.0)),
                    (1.0, id.with_offset(0.0, 6.0)),
                ]),
                KeyframeTiming::ms(1100.0)
                    .ease(Easing::EASE_IN_OUT_SINE)
                    .direction(PlaybackDirection::Alternate)
                    .infinite(),
            ),
            Self::HeartbeatLoop => MotionSpec::new(
                kf(&[
                    (0.0, id),
                    (0.12, id.with_scale(1.14)),
                    (0.24, id),
                    (0.36, id.with_scale(1.10)),
                    (0.60, id),
                    (1.0, id),
                ]),
                KeyframeTiming::ms(1400.0).ease(Easing::EaseInOut).repeat_synced(),
            ),
        }
    }
}

impl From<MotionPreset> for MotionSpec {
    fn from(preset: MotionPreset) -> Self {
        preset.spec()
    }
}
