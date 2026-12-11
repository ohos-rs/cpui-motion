# Changelog

All notable changes to `cpui-motion` are documented in this file.

## [0.2.0] - 2026-12-11

### Changed

- **Breaking:** Upgraded `cpui` dependency from `0.1.2` to `0.2.0` (compatible with `0.2.x`).
- Adapted `MotionContainer` / `StyleMotionSlot` for `cpui 0.2.0`'s per-corner `Style::radius: Corners` by splitting corner radii into a dedicated 4-channel animation track and adding a 4-channel `margin` animation track.
- Updated `FlipBuilder` to forward `cpui 0.2.0`'s `Style::{margin, absolute, inset}` layout positioning fields onto the outer FLIP anchor while resetting them on the inner visual box.

### Added

- Implemented `Animatable` for `cpui::Corners` (4-channel per-corner radius animation).
- Added `.m()`, `.mx()`, `.my()`, `.margin()`, `.rounded_corners()`, `.rounded_t()`, `.rounded_b()`, `.rounded_l()`, and `.rounded_r()` builder methods on `MotionContainer`.

## [0.1.0] - 2026-12-01

### Added

- Initial release of `cpui-motion` with zero-allocation stack-packed `Animatable` channels, closed-form `Spring` / `Tween` / `Inertia` / `Keyframes`, `Presence` & `PresenceGroup`, `Flip` / `follow_rect` / `Reveal`, `Draggable` & `VelocityTracker`, `MotionContainer`, `Variants` & `Stagger`, and the optional `effects` catalog (137 `Effect` animations, 24 `Presence` transitions, design-system tokens, choreography helpers, and procedural UI effects).
