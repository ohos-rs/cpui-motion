//! Out-of-the-box component-level enter/exit [`Presence`] transitions
//! for dialogs, popovers, tooltips, toasts, drawers, sheets, lists, badges,
//! backdrops, and page/tab transitions.

use crate::animatable::MotionTransform;
use crate::easing::Easing;
use crate::presence::{IntoPresenceConfig, PresenceConfig};
use crate::spring::Spring;
use crate::transition::Transition;
use crate::tween::Tween;

/// Ready-to-use enter/exit transitions for common UI components and routes.
///
/// Pass directly to [`crate::MotionUiExt::presence`] or
/// [`crate::MotionUiExt::presence_group`], or customize via `.config()` /
/// `.with_transition(...)`.
///
/// Enabled by the `effects` Cargo feature (disabled by default).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Presence {
    /// Centered dialog: smooth fade + 16 px rise with snappy enter and quick exit.
    Dialog,
    /// Emphasized modal: bouncy spring fade + scale from 92% + subtle 12 px rise.
    Modal,
    /// Anchored popover: crisp fade + 8 px rise, fast 140 ms exit.
    Popover,
    /// Dropdown menu: crisp fade + 10 px drop from trigger, snappy spring.
    Dropdown,
    /// Lightweight tooltip: ultra-fast fade + 4 px lift (`120 ms` / `90 ms`).
    Tooltip,
    /// Notification toast entering from the top edge.
    ToastTop,
    /// Notification toast entering from the bottom edge.
    ToastBottom,
    /// Notification toast sliding in from the left edge.
    ToastLeft,
    /// Notification toast sliding in from the right edge.
    ToastRight,
    /// Full-height drawer gliding in from the left (`240 px`).
    DrawerLeft,
    /// Full-height drawer gliding in from the right (`240 px`).
    DrawerRight,
    /// Bottom sheet rising cleanly (`180 px`, unfaded slide).
    BottomSheet,
    /// Top sheet dropping cleanly (`160 px`, unfaded slide).
    TopSheet,
    /// Alert banner dropping 20 px with fade.
    Banner,
    /// Individual menu item subtle fade + 6 px horizontal glide.
    MenuItem,
    /// List row insert/remove fade + 12 px vertical glide.
    ListItem,
    /// Notification badge or chip bouncy pop (`scale 0.5 -> 1.0`).
    Badge,
    /// Scrim / backdrop pure opacity fade (`180 ms` in / `140 ms` out).
    Backdrop,
    /// Forward route / page push transition (enters from right, exits left).
    PagePush,
    /// Backward route / page pop transition (enters from left, exits right).
    PagePop,
    /// Clean route / page crossfade (`200 ms`).
    PageCrossfade,
    /// Tab panel sliding in from the right and exiting left.
    TabSlideLeft,
    /// Tab panel sliding in from the left and exiting right.
    TabSlideRight,
    /// Media / preview card zoom + fade (`0.88 -> 1.0`).
    ZoomCard,
}

impl Presence {
    /// Every built-in [`Presence`] transition (24 total).
    pub const ALL: &[Self] = &[
        Self::Dialog,
        Self::Modal,
        Self::Popover,
        Self::Dropdown,
        Self::Tooltip,
        Self::ToastTop,
        Self::ToastBottom,
        Self::ToastLeft,
        Self::ToastRight,
        Self::DrawerLeft,
        Self::DrawerRight,
        Self::BottomSheet,
        Self::TopSheet,
        Self::Banner,
        Self::MenuItem,
        Self::ListItem,
        Self::Badge,
        Self::Backdrop,
        Self::PagePush,
        Self::PagePop,
        Self::PageCrossfade,
        Self::TabSlideLeft,
        Self::TabSlideRight,
        Self::ZoomCard,
    ];

    /// Human-readable camelCase name for this transition.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Dialog => "dialog",
            Self::Modal => "modal",
            Self::Popover => "popover",
            Self::Dropdown => "dropdown",
            Self::Tooltip => "tooltip",
            Self::ToastTop => "toastTop",
            Self::ToastBottom => "toastBottom",
            Self::ToastLeft => "toastLeft",
            Self::ToastRight => "toastRight",
            Self::DrawerLeft => "drawerLeft",
            Self::DrawerRight => "drawerRight",
            Self::BottomSheet => "bottomSheet",
            Self::TopSheet => "topSheet",
            Self::Banner => "banner",
            Self::MenuItem => "menuItem",
            Self::ListItem => "listItem",
            Self::Badge => "badge",
            Self::Backdrop => "backdrop",
            Self::PagePush => "pagePush",
            Self::PagePop => "pagePop",
            Self::PageCrossfade => "pageCrossfade",
            Self::TabSlideLeft => "tabSlideLeft",
            Self::TabSlideRight => "tabSlideRight",
            Self::ZoomCard => "zoomCard",
        }
    }

    /// Builds the [`PresenceConfig<MotionTransform>`] for this transition.
    #[must_use]
    pub fn config(self) -> PresenceConfig<MotionTransform> {
        let id = MotionTransform::IDENTITY;
        match self {
            Self::Dialog => PresenceConfig::new(
                id.with_opacity(0.0).with_offset(0.0, 16.0).with_scale(0.96),
                id,
                id.with_opacity(0.0).with_offset(0.0, 10.0).with_scale(0.97),
                Spring::snappy(),
            )
            .exit_transition(Tween::ms(160.0).ease(Easing::EASE_IN_CUBIC)),

            Self::Modal => PresenceConfig::new(
                id.with_opacity(0.0).with_offset(0.0, 12.0).with_scale(0.92),
                id,
                id.with_opacity(0.0).with_offset(0.0, 8.0).with_scale(0.94),
                Spring::bouncy(),
            )
            .exit_transition(Tween::ms(180.0).ease(Easing::EASE_IN_CUBIC)),

            Self::Popover => PresenceConfig::new(
                id.with_opacity(0.0).with_offset(0.0, 8.0).with_scale(0.96),
                id,
                id.with_opacity(0.0).with_offset(0.0, 6.0).with_scale(0.97),
                Spring::stiff(),
            )
            .exit_transition(Tween::ms(130.0).ease(Easing::EaseIn)),

            Self::Dropdown => PresenceConfig::new(
                id.with_opacity(0.0).with_offset(0.0, -10.0).with_scale(0.97),
                id,
                id.with_opacity(0.0).with_offset(0.0, -8.0).with_scale(0.97),
                Spring::snappy(),
            )
            .exit_transition(Tween::ms(140.0).ease(Easing::EaseIn)),

            Self::Tooltip => PresenceConfig::new(
                id.with_opacity(0.0).with_offset(0.0, 4.0),
                id,
                id.with_opacity(0.0).with_offset(0.0, 3.0),
                Tween::ms(120.0).ease(Easing::EASE_OUT_CUBIC),
            )
            .exit_transition(Tween::ms(90.0).ease(Easing::EaseIn)),

            Self::ToastTop => PresenceConfig::new(
                id.with_opacity(0.0).with_offset(0.0, -28.0),
                id,
                id.with_opacity(0.0).with_offset(0.0, -20.0),
                Spring::snappy(),
            )
            .exit_transition(Tween::ms(180.0).ease(Easing::EASE_IN_CUBIC)),

            Self::ToastBottom => PresenceConfig::new(
                id.with_opacity(0.0).with_offset(0.0, 28.0),
                id,
                id.with_opacity(0.0).with_offset(0.0, 20.0),
                Spring::snappy(),
            )
            .exit_transition(Tween::ms(180.0).ease(Easing::EASE_IN_CUBIC)),

            Self::ToastLeft => PresenceConfig::new(
                id.with_opacity(0.0).with_offset(-40.0, 0.0),
                id,
                id.with_opacity(0.0).with_offset(-32.0, 0.0),
                Spring::snappy(),
            )
            .exit_transition(Tween::ms(180.0).ease(Easing::EASE_IN_CUBIC)),

            Self::ToastRight => PresenceConfig::new(
                id.with_opacity(0.0).with_offset(40.0, 0.0),
                id,
                id.with_opacity(0.0).with_offset(32.0, 0.0),
                Spring::snappy(),
            )
            .exit_transition(Tween::ms(180.0).ease(Easing::EASE_IN_CUBIC)),

            Self::DrawerLeft => PresenceConfig::new(
                id.with_offset(-240.0, 0.0),
                id,
                id.with_offset(-240.0, 0.0),
                Spring::smooth(),
            )
            .exit_transition(Tween::ms(220.0).ease(Easing::EASE_IN_CUBIC)),

            Self::DrawerRight => PresenceConfig::new(
                id.with_offset(240.0, 0.0),
                id,
                id.with_offset(240.0, 0.0),
                Spring::smooth(),
            )
            .exit_transition(Tween::ms(220.0).ease(Easing::EASE_IN_CUBIC)),

            Self::BottomSheet => PresenceConfig::new(
                id.with_offset(0.0, 180.0),
                id,
                id.with_offset(0.0, 180.0),
                Spring::smooth(),
            )
            .exit_transition(Tween::ms(220.0).ease(Easing::EASE_IN_CUBIC)),

            Self::TopSheet => PresenceConfig::new(
                id.with_offset(0.0, -160.0),
                id,
                id.with_offset(0.0, -160.0),
                Spring::smooth(),
            )
            .exit_transition(Tween::ms(220.0).ease(Easing::EASE_IN_CUBIC)),

            Self::Banner => PresenceConfig::new(
                id.with_opacity(0.0).with_offset(0.0, -20.0),
                id,
                id.with_opacity(0.0).with_offset(0.0, -16.0),
                Spring::snappy(),
            )
            .exit_transition(Tween::ms(180.0).ease(Easing::EASE_IN_CUBIC)),

            Self::MenuItem => PresenceConfig::new(
                id.with_opacity(0.0).with_offset(-8.0, 0.0),
                id,
                id.with_opacity(0.0).with_offset(-6.0, 0.0),
                Tween::ms(160.0).ease(Easing::EASE_OUT_CUBIC),
            )
            .exit_transition(Tween::ms(110.0).ease(Easing::EaseIn)),

            Self::ListItem => PresenceConfig::new(
                id.with_opacity(0.0).with_offset(0.0, 12.0),
                id,
                id.with_opacity(0.0).with_offset(0.0, -10.0),
                Spring::snappy(),
            )
            .exit_transition(Tween::ms(170.0).ease(Easing::EaseIn)),

            Self::Badge => PresenceConfig::new(
                id.with_opacity(0.0).with_scale(0.5),
                id,
                id.with_opacity(0.0).with_scale(0.5),
                Spring::bouncy(),
            )
            .exit_transition(Tween::ms(150.0).ease(Easing::EaseIn)),

            Self::Backdrop => PresenceConfig::new(
                id.with_opacity(0.0),
                id,
                id.with_opacity(0.0),
                Tween::ms(180.0).ease(Easing::EaseOut),
            )
            .exit_transition(Tween::ms(140.0).ease(Easing::EaseIn)),

            Self::PagePush => PresenceConfig::new(
                id.with_opacity(0.0).with_offset(44.0, 0.0),
                id,
                id.with_opacity(0.0).with_offset(-24.0, 0.0),
                Spring::smooth(),
            )
            .exit_transition(Tween::ms(200.0).ease(Easing::EASE_IN_OUT_CUBIC)),

            Self::PagePop => PresenceConfig::new(
                id.with_opacity(0.0).with_offset(-44.0, 0.0),
                id,
                id.with_opacity(0.0).with_offset(24.0, 0.0),
                Spring::smooth(),
            )
            .exit_transition(Tween::ms(200.0).ease(Easing::EASE_IN_OUT_CUBIC)),

            Self::PageCrossfade => PresenceConfig::new(
                id.with_opacity(0.0),
                id,
                id.with_opacity(0.0),
                Tween::ms(200.0).ease(Easing::EASE_IN_OUT_CUBIC),
            ),

            Self::TabSlideLeft => PresenceConfig::new(
                id.with_opacity(0.0).with_offset(28.0, 0.0),
                id,
                id.with_opacity(0.0).with_offset(-28.0, 0.0),
                Spring::snappy(),
            )
            .exit_transition(Tween::ms(150.0).ease(Easing::EaseIn)),

            Self::TabSlideRight => PresenceConfig::new(
                id.with_opacity(0.0).with_offset(-28.0, 0.0),
                id,
                id.with_opacity(0.0).with_offset(28.0, 0.0),
                Spring::snappy(),
            )
            .exit_transition(Tween::ms(150.0).ease(Easing::EaseIn)),

            Self::ZoomCard => PresenceConfig::new(
                id.with_opacity(0.0).with_scale(0.88),
                id,
                id.with_opacity(0.0).with_scale(0.9),
                Spring::snappy(),
            )
            .exit_transition(Tween::ms(170.0).ease(Easing::EASE_IN_CUBIC)),
        }
    }

    /// Builds the config while overriding both enter and exit transitions.
    #[must_use]
    pub fn with_transition(
        self,
        transition: impl Into<Transition>,
    ) -> PresenceConfig<MotionTransform> {
        let t = transition.into();
        let mut cfg = self.config();
        cfg.enter_transition = t;
        cfg.exit_transition = t;
        cfg
    }
}

impl From<Presence> for PresenceConfig<MotionTransform> {
    fn from(transition: Presence) -> Self {
        transition.config()
    }
}

impl IntoPresenceConfig for Presence {
    type Value = MotionTransform;

    fn into_presence_config(self) -> PresenceConfig<MotionTransform> {
        self.config()
    }
}
