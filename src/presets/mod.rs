//! Out-of-the-box animation preset catalog enabled via the `presets` Cargo feature
//! (disabled by default to keep the core crate minimal).
//!
//! Enable in `Cargo.toml`:
//!
//! ```toml
//! [dependencies]
//! cpui-motion = { version = "0.1", features = ["presets"] }
//! ```
//!
//! # What's included
//!
//! - [`MotionPreset`] & [`MotionGroup`]: **137** stack-allocated keyframe animations across
//!   Enter (51), Exit (43), Attention (24), and Loop (19) categories — zero heap allocations.
//! - [`PresencePreset`]: **24** ready-to-use UI component enter/exit presets (dialogs, modals,
//!   popovers, dropdowns, tooltips, toasts, drawers, sheets, badges, backdrops, page & tab
//!   transitions).
//! - [`springs`] & [`easings`]: Design-system tokens calibrated to Apple HIG (`SwiftUI`),
//!   Material Design 3, Fluent UI, and Tailwind CSS.
//! - [`choreography`]: Ready-made stagger & orchestration patterns (`list_cascade`,
//!   `menu_cascade`, `hero_entrance`, `grid_center_ripple`, `grid_ripple_from`, `exit_reverse`,
//!   `modal_sequence`).
//! - [`effects`]: Allocation-free procedural UI animations (`shimmer`, `skeleton_pulse`,
//!   `typing_dots`, `spinner_angle`, `pulse_ring`, `indeterminate_bar`, `count_up`,
//!   `typewriter`, `rainbow_oklab`, `marquee`).
//! - Interactive [`MotionContainer`](crate::MotionContainer) shortcuts:
//!   `.preset_card_lift()`, `.preset_tactile_press()`, `.preset_nudge_right()`,
//!   `.preset_nudge_left()`, `.preset_nudge_up()`, `.preset_soft_highlight()`.

pub mod choreography;
pub mod effects;
mod motion;
mod presence;
mod tokens;

pub use motion::{MotionGroup, MotionPreset};
pub use presence::PresencePreset;
pub use tokens::{easings, springs};
