//! Out-of-the-box animation catalog enabled via the `effects` Cargo feature
//! (disabled by default to keep the core crate minimal).
//!
//! Enable in `Cargo.toml`:
//!
//! ```toml
//! [dependencies]
//! cpui-motion = { version = "0.1", features = ["effects"] }
//! ```
//!
//! # What's included
//!
//! - [`Effect`] & [`EffectGroup`]: **137** stack-allocated keyframe animations across
//!   Enter (51), Exit (43), Attention (24), and Loop (19) categories — zero heap allocations.
//! - [`Presence`]: **24** ready-to-use UI component enter/exit transitions (dialogs, modals,
//!   popovers, dropdowns, tooltips, toasts, drawers, sheets, badges, backdrops, page & tab
//!   transitions) passed directly to [`crate::MotionUiExt::presence`] and
//!   [`crate::MotionUiExt::presence_group`].
//! - [`springs`] & [`easings`]: Design-system motion tokens calibrated to Apple HIG (`SwiftUI`),
//!   Material Design 3, Fluent UI, and Tailwind CSS.
//! - [`choreography`]: Ready-made stagger & orchestration patterns (`list_cascade`,
//!   `menu_cascade`, `hero_entrance`, `grid_center_ripple`, `grid_ripple_from`, `exit_reverse`,
//!   `modal_sequence`).
//! - Procedural UI animations (also available directly on `Ui` via [`crate::MotionUiExt`]):
//!   [`shimmer`], [`skeleton_pulse`], [`typing_dots`], [`spinner_angle`], [`pulse_ring`],
//!   [`indeterminate_bar`], [`count_up`], [`typewriter`], [`rainbow_oklab`], [`marquee`].
//! - Interactive [`MotionContainer`](crate::MotionContainer) modifiers:
//!   `.hover_lift()`, `.tactile()`, `.nudge_right()`, `.nudge_left()`, `.nudge_up()`,
//!   `.hover_highlight()`.

pub mod choreography;
mod motion;
mod presence;
mod procedural;
mod tokens;

pub use motion::{Effect, EffectGroup};
pub use presence::Presence;
pub use procedural::{
    MAX_TYPING_DOTS, count_up, indeterminate_bar, marquee, pulse_ring, rainbow_oklab, shimmer,
    skeleton_pulse, spinner_angle, typewriter, typing_dots,
};
pub use tokens::{easings, springs};
