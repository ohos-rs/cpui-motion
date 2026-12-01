//! State-driven, velocity-preserving, zero-allocation animation library for [`cpui`].
//!
//! Designed around CPUI's immediate-mode CPU rendering architecture while drawing from
//! GPUI's closed-form springs, `gpui-motion`'s state-driven ergonomics, and NSH's
//! animation math and pointer-first discipline.
//!
//! # Core guarantees
//!
//! - **State-driven & velocity-preserving**: declare target values every frame; mid-flight
//!   retargeting keeps momentum with closed-form physics across underdamped, critically
//!   damped, and overdamped regimes.
//! - **Zero per-frame heap allocation**: [`Animatable`] values pack into up to [`MAX_CHANNELS`]
//!   `f32` channels on the stack, [`Keyframes`] hold up to [`MAX_KEYFRAMES`] stops inline,
//!   and frame state lives in CPUI's scoped `ui.local_mut` (auto-GC'd on unmount).
//! - **CPU-friendly & idle-silent**: calls `ui.request_repaint()` only while active, snaps
//!   exactly to targets on settle so CPUI's damage hash reports zero redraw when idle, and
//!   supports optional `max_fps` quantization to skip unnecessary CPU rasterization.
//! - **Multi-pass safe**: uses `ui.elapsed()` so CPUI's 2–4 layout/input settlement passes
//!   within a single frame never double-step physics and never drop repaint requests.
//! - **Reduced motion**: automatically follows `ui.theme().motion <= 0.0` (with subtree and
//!   per-animation overrides via [`MotionConfig`] and [`ReducedMotion`]).
//!
//! # Optional `presets` feature (off by default)
//!
//! Enable `features = ["presets"]` to unlock the ready-made preset catalog:
//! 137 keyframe `MotionPreset` effects, 24 UI component `PresencePreset` transitions,
//! design-system springs & easings (`SwiftUI`, Material 3, Fluent, Tailwind),
//! choreography presets, interactive `MotionContainer` modifiers, and procedural UI
//! effects (shimmer, typing dots, pulse rings, indeterminate progress bars, count-up,
//! typewriter, Oklab rainbow, marquee).
//!
//! # Quick start
//!
//! ```
//! use cpui::{App, Color, Context, Offscreen, Theme, Ui};
//! use cpui_motion::prelude::*;
//!
//! struct Panel {
//!     open: bool,
//! }
//!
//! impl App for Panel {
//!     fn ui(&mut self, ui: &mut Ui<'_>) {
//!         if ui.button("Toggle").clicked() {
//!             self.open = !self.open;
//!         }
//!         let (x, bg) = ui.motion(
//!             "panel",
//!             (
//!                 if self.open { 240.0_f32 } else { 0.0 },
//!                 if self.open { Color::hex(0x2563eb) } else { Color::hex(0x27272a) },
//!             ),
//!             Spring::snappy(),
//!         );
//!         ui.row().size(80, 40).offset(x, 0).bg(bg).rounded(8).children(|_| {});
//!     }
//! }
//!
//! # fn main() -> Result<(), cpui::Error> {
//! let mut target = Offscreen::new(400.0, 120.0, 1.0)?;
//! let mut ctx = Context::new(Theme::light());
//! let mut app = Panel { open: false };
//! let out = ctx.frame(&mut target, &mut app);
//! assert!(out.drawn);
//! # Ok(())
//! # }
//! ```

mod animatable;
mod container;
mod easing;
mod engine;
mod ext;
mod gesture;
mod inertia;
mod keyframes;
mod layout;
mod presence;
mod preset;
#[cfg(feature = "presets")]
pub mod presets;
mod spring;
mod transition;
mod tween;
mod value;
mod variants;

pub use animatable::{Animatable, Interpolate, MAX_CHANNELS, MotionTransform, OklabColor, Phase};
pub use container::MotionContainer;
pub use easing::{Curve, EaseMode, Easing, StepPosition, heartbeat, sample_easing};
pub use engine::MotionOutput;
pub use ext::{KeyframesBuilder, MotionBuilder, MotionUiExt};
pub use gesture::{
    DragAxis, DragConfig, DragRelease, DragState, DraggableBuilder, MAX_SNAP_POINTS,
    VelocityTracker, drag_state, update_drag,
};
pub use inertia::{DEFAULT_DECELERATION, DEFAULT_REST_SPEED, Inertia, sample_decay};
pub use keyframes::{Keyframe, KeyframeTiming, Keyframes, MAX_KEYFRAMES, ResolvedKeyframes};
pub use layout::{FlipBuilder, RevealAxis, RevealBuilder, flip_rect, follow_rect};
pub use presence::{PresenceConfig, PresencePhase, PresenceState, presence, presence_group};
pub use preset::{MotionKind, MotionSpec};
#[cfg(feature = "presets")]
pub use presets::{MotionGroup, MotionPreset, PresencePreset};
pub use spring::{MAX_SAMPLES, Spring, SpringState, sample_spring};
pub use transition::{MotionConfig, Playback, ReducedMotion, Transition, with_motion_config};
pub use tween::{PlaybackDirection, Repeat, Tween};
pub use value::{
    DiffClamp, Extrapolate, Interpolation, MAX_SEQUENCE_STEPS, MotionValue, Sequence, SequenceStep,
    interpolate_animatable, interpolate_colors, interpolate_oklab_colors, interpolate_range,
    interpolate_range_with,
};
pub use variants::{Orchestration, Stagger, StaggerFrom, VariantScope, When, stagger_steps};

/// Convenient glob import for everyday animation code.
pub mod prelude {
    pub use crate::{
        Animatable, Curve, DragAxis, DragConfig, DragRelease, DragState, EaseMode, Easing,
        Extrapolate, Inertia, Interpolate, Keyframe, KeyframeTiming, Keyframes, MotionConfig,
        MotionContainer, MotionKind, MotionOutput, MotionSpec, MotionTransform, MotionUiExt,
        MotionValue, OklabColor, Orchestration, Phase, Playback, PlaybackDirection, PresenceConfig,
        PresencePhase, PresenceState, ReducedMotion, Repeat, RevealAxis, Sequence, Spring, Stagger,
        StaggerFrom, StepPosition, Transition, Tween, VariantScope, When,
    };
    #[cfg(feature = "presets")]
    pub use crate::{MotionGroup, MotionPreset, PresencePreset};
}
