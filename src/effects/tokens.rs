//! Design-system spring and easing tokens calibrated to Apple HIG (`SwiftUI`),
//! Material Design 3, Fluent UI, and Tailwind CSS.

/// Ready-made [`Spring`](crate::Spring) physics calibrated to major design systems.
pub mod springs {
    use std::time::Duration;

    use crate::spring::Spring;

    // --- Apple HIG / SwiftUI ---

    /// `SwiftUI` default spring (`duration = 550 ms`, `bounce = 0.0`).
    #[must_use]
    pub fn swiftui_default() -> Spring {
        Spring::from_duration_bounce(Duration::from_millis(550), 0.0)
    }

    /// `SwiftUI` smooth spring (`duration = 500 ms`, `bounce = 0.0`).
    #[must_use]
    pub fn swiftui_smooth() -> Spring {
        Spring::from_duration_bounce(Duration::from_millis(500), 0.0)
    }

    /// `SwiftUI` snappy spring (`duration = 500 ms`, `bounce = 0.15`).
    #[must_use]
    pub fn swiftui_snappy() -> Spring {
        Spring::from_duration_bounce(Duration::from_millis(500), 0.15)
    }

    /// `SwiftUI` bouncy spring (`duration = 500 ms`, `bounce = 0.30`).
    #[must_use]
    pub fn swiftui_bouncy() -> Spring {
        Spring::from_duration_bounce(Duration::from_millis(500), 0.30)
    }

    /// iOS modal sheet presentation spring (`response = 380 ms`, `damping_ratio = 0.86`).
    #[must_use]
    pub fn ios_sheet() -> Spring {
        Spring::from_response_damping(380.0, 0.86)
    }

    /// iOS rubber-band scroll boundary rebound (`response = 420 ms`, `damping_ratio = 1.0`).
    #[must_use]
    pub fn ios_scroll_bounce() -> Spring {
        Spring::from_response_damping(420.0, 1.0)
    }

    /// macOS dock / playful hover spring (`stiffness = 380`, `damping = 18`).
    #[must_use]
    pub const fn macos_dock() -> Spring {
        Spring::new(380.0, 18.0, 1.0)
    }

    // --- Material Design 3 Expressive ---

    /// Material 3 fast spatial spring (small controls, switches, icons).
    #[must_use]
    pub const fn m3_fast_spatial() -> Spring {
        Spring::new(1400.0, 67.3, 1.0)
    }

    /// Material 3 default spatial spring (cards, lists, chips).
    #[must_use]
    pub const fn m3_default_spatial() -> Spring {
        Spring::new(700.0, 47.6, 1.0)
    }

    /// Material 3 slow spatial spring (sheets, dialogs, large layout shifts).
    #[must_use]
    pub const fn m3_slow_spatial() -> Spring {
        Spring::new(300.0, 31.2, 1.0)
    }

    /// Material 3 fast effects spring (critically damped color / opacity).
    #[must_use]
    pub const fn m3_fast_effects() -> Spring {
        Spring::new(3800.0, 123.3, 1.0)
    }

    /// Material 3 default effects spring (critically damped color / opacity).
    #[must_use]
    pub const fn m3_default_effects() -> Spring {
        Spring::new(1600.0, 80.0, 1.0)
    }

    /// Material 3 slow effects spring (critically damped large crossfades).
    #[must_use]
    pub const fn m3_slow_effects() -> Spring {
        Spring::new(800.0, 56.6, 1.0)
    }

    // --- Tactile & Micro-interaction ---

    /// Crisp micro-button tap response (`response = 180 ms`, `damping_ratio = 0.85`).
    #[must_use]
    pub fn button_tap() -> Spring {
        Spring::from_response_damping(180.0, 0.85)
    }

    /// Tactile toggle / switch thumb spring (`response = 240 ms`, `damping_ratio = 0.78`).
    #[must_use]
    pub fn toggle_thumb() -> Spring {
        Spring::from_response_damping(240.0, 0.78)
    }

    /// Heavy magnetic card drag settle (`stiffness = 180`, `damping = 24`, `mass = 1.2`).
    #[must_use]
    pub const fn magnetic_card() -> Spring {
        Spring::new(180.0, 24.0, 1.2)
    }

    /// High-energy celebratory pop (`stiffness = 420`, `damping = 14`, `mass = 1.0`).
    #[must_use]
    pub const fn celebratory() -> Spring {
        Spring::new(420.0, 14.0, 1.0)
    }
}

/// Ready-made [`Easing`](crate::Easing) curves calibrated to major design systems.
pub mod easings {
    use crate::easing::Easing;

    // --- Material Design 3 ---

    /// Material 3 Standard (`cubic-bezier(0.2, 0.0, 0.0, 1.0)`).
    pub const M3_STANDARD: Easing = Easing::CubicBezier(0.2, 0.0, 0.0, 1.0);
    /// Material 3 Standard Decelerate (`cubic-bezier(0.0, 0.0, 0.0, 1.0)`).
    pub const M3_STANDARD_DECELERATE: Easing = Easing::CubicBezier(0.0, 0.0, 0.0, 1.0);
    /// Material 3 Standard Accelerate (`cubic-bezier(0.3, 0.0, 1.0, 1.0)`).
    pub const M3_STANDARD_ACCELERATE: Easing = Easing::CubicBezier(0.3, 0.0, 1.0, 1.0);
    /// Material 3 Emphasized Decelerate (`cubic-bezier(0.05, 0.7, 0.1, 1.0)`).
    pub const M3_EMPHASIZED_DECELERATE: Easing = Easing::CubicBezier(0.05, 0.7, 0.1, 1.0);
    /// Material 3 Emphasized Accelerate (`cubic-bezier(0.3, 0.0, 0.8, 0.15)`).
    pub const M3_EMPHASIZED_ACCELERATE: Easing = Easing::CubicBezier(0.3, 0.0, 0.8, 0.15);

    // --- Fluent UI (Microsoft) ---

    /// Fluent UI Fast Invoke (`cubic-bezier(0.0, 0.0, 0.0, 1.0)`).
    pub const FLUENT_FAST_INVOKE: Easing = Easing::CubicBezier(0.0, 0.0, 0.0, 1.0);
    /// Fluent UI Decelerate Max (`cubic-bezier(0.1, 0.9, 0.2, 1.0)`).
    pub const FLUENT_DECELERATE_MAX: Easing = Easing::CubicBezier(0.1, 0.9, 0.2, 1.0);
    /// Fluent UI Accelerate Max (`cubic-bezier(0.9, 0.1, 1.0, 0.2)`).
    pub const FLUENT_ACCELERATE_MAX: Easing = Easing::CubicBezier(0.9, 0.1, 1.0, 0.2);
    /// Fluent UI Easy Ease (`cubic-bezier(0.33, 0.0, 0.67, 1.0)`).
    pub const FLUENT_EASY_EASE: Easing = Easing::CubicBezier(0.33, 0.0, 0.67, 1.0);

    // --- Apple / Web / Expressive ---

    /// Apple HIG default ease-in-out (`cubic-bezier(0.42, 0.0, 0.58, 1.0)`).
    pub const APPLE_EASE_IN_OUT: Easing = Easing::CubicBezier(0.42, 0.0, 0.58, 1.0);
    /// Tailwind `ease-out` (`cubic-bezier(0.0, 0.0, 0.2, 1.0)`).
    pub const TAILWIND_OUT: Easing = Easing::CubicBezier(0.0, 0.0, 0.2, 1.0);
    /// Tailwind `ease-in-out` (`cubic-bezier(0.4, 0.0, 0.2, 1.0)`).
    pub const TAILWIND_IN_OUT: Easing = Easing::CubicBezier(0.4, 0.0, 0.2, 1.0);
    /// Crisp snappy snap (`cubic-bezier(0.16, 1.0, 0.3, 1.0)`).
    pub const SNAPPY: Easing = Easing::CubicBezier(0.16, 1.0, 0.3, 1.0);
    /// Playful overshoot (`cubic-bezier(0.34, 1.56, 0.64, 1.0)`).
    pub const OVERSHOOT: Easing = Easing::CubicBezier(0.34, 1.56, 0.64, 1.0);
    /// Subtle wind-up anticipation (`cubic-bezier(0.36, 0.0, 0.66, -0.56)`).
    pub const ANTICIPATION: Easing = Easing::CubicBezier(0.36, 0.0, 0.66, -0.56);
    /// Smooth exponential settle (`cubic-bezier(0.22, 1.0, 0.36, 1.0)`).
    pub const SILK_OUT: Easing = Easing::CubicBezier(0.22, 1.0, 0.36, 1.0);
}
