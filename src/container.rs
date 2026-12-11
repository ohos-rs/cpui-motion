//! Animated CPUI container ([`MotionContainer`]) with physics-backed style transitions,
//! mount enter animations, and hover/press/focus states.

use std::hash::Hash;

use cpui::{Color, Corners, Edges, Length, Response, Shadow, Sizing, Style, Ui};

use crate::animatable::{Animatable, MAX_CHANNELS};
use crate::engine::{ChannelEngine, StepParams, resolve_runtime_settings};
use crate::transition::{Playback, ReducedMotion, Transition};

/// Compact, inline, zero-allocation state animating visual and numeric properties of a CPUI [`Style`].
#[derive(Debug, Clone, Copy, Default)]
struct StyleMotionSlot {
    initialized: bool,
    hovered: bool,
    pressed: bool,
    focused: bool,
    /// Slot 0: `[offset_x, offset_y, opacity, gap, fixed_w, fixed_h]` (6 channels)
    geom: ChannelEngine,
    /// Slot 1: `radius` `[top_left, top_right, bottom_right, bottom_left]` (4 channels)
    radius: ChannelEngine,
    /// Slot 2: `padding` `[left, right, top, bottom]` (4 channels)
    padding: ChannelEngine,
    /// Slot 3: `margin` `[left, right, top, bottom]` (4 channels)
    margin: ChannelEngine,
    /// Slot 4: `background` `[r, g, b, a]` (4 channels) + `has_bg`
    bg: ChannelEngine,
    has_bg: bool,
    /// Slot 5: `border` `[width, r, g, b, a]` (5 channels) + `has_border`
    border: ChannelEngine,
    has_border: bool,
    /// Slot 6: `shadow` `[blur, offset, r, g, b, a]` (6 channels) + `has_shadow`
    shadow: ChannelEngine,
    has_shadow: bool,
    /// Slot 7: `ring` `[width, r, g, b, a]` (5 channels) + `has_ring`
    ring: ChannelEngine,
    has_ring: bool,
}

fn pack_geom(style: &Style) -> [f32; MAX_CHANNELS] {
    let mut out = [0.0; MAX_CHANNELS];
    out[0] = style.offset.0;
    out[1] = style.offset.1;
    out[2] = style.opacity;
    out[3] = style.gap;
    out[4] = match style.width {
        Sizing::Fixed(w) => w,
        _ => 0.0,
    };
    out[5] = match style.height {
        Sizing::Fixed(h) => h,
        _ => 0.0,
    };
    out
}

fn pack_color_opt(color: Option<Color>, fallback_rgb: [f32; MAX_CHANNELS]) -> [f32; MAX_CHANNELS] {
    let mut out = [0.0; MAX_CHANNELS];
    match color {
        Some(c) => c.to_channels(&mut out),
        None => {
            // Keep existing RGB and fade alpha to 0 (prevents dark flash when fading out!).
            out[0] = fallback_rgb[0];
            out[1] = fallback_rgb[1];
            out[2] = fallback_rgb[2];
            out[3] = 0.0;
        }
    }
    out
}

fn pack_line_opt(line: Option<(f32, Color)>, fallback: [f32; MAX_CHANNELS]) -> [f32; MAX_CHANNELS] {
    let mut out = [0.0; MAX_CHANNELS];
    match line {
        Some((w, c)) => {
            out[0] = w;
            out[1] = c.r;
            out[2] = c.g;
            out[3] = c.b;
            out[4] = c.a;
        }
        None => {
            out[0] = fallback[0];
            out[1] = fallback[1];
            out[2] = fallback[2];
            out[3] = fallback[3];
            out[4] = 0.0;
        }
    }
    out
}

fn pack_shadow_opt(shadow: Option<Shadow>, fallback: [f32; MAX_CHANNELS]) -> [f32; MAX_CHANNELS] {
    let mut out = [0.0; MAX_CHANNELS];
    match shadow {
        Some(s) => s.to_channels(&mut out),
        None => {
            out[0] = fallback[0];
            out[1] = fallback[1];
            out[2] = fallback[2];
            out[3] = fallback[3];
            out[4] = fallback[4];
            out[5] = 0.0;
        }
    }
    out
}

impl StyleMotionSlot {
    #[allow(clippy::too_many_arguments)]
    fn step(
        &mut self,
        target: Style,
        initial: Option<Style>,
        transition: Transition,
        reduced: bool,
        time_scale: f32,
        max_dt: Option<f32>,
        now: f64,
    ) -> (Style, bool) {
        let mut any_active = false;

        // 1. Geometry + opacity + gap + fixed size
        let geom_target = pack_geom(&target);
        let geom_init = initial.as_ref().map(pack_geom);
        let (geom_out, _, a0) = self.geom.update(StepParams {
            channels: 6,
            epsilon: 0.001,
            target: geom_target,
            initial: geom_init,
            transition,
            playback: Playback::Running,
            reduced,
            time_scale,
            max_dt,
            now,
        });
        any_active |= a0;

        // 2. Per-corner radius (`Corners`)
        let mut rad_target = [0.0; MAX_CHANNELS];
        target.radius.to_channels(&mut rad_target);
        let rad_init = initial.map(|s| {
            let mut ch = [0.0; MAX_CHANNELS];
            s.radius.to_channels(&mut ch);
            ch
        });
        let (rad_out, _, a_rad) = self.radius.update(StepParams {
            channels: 4,
            epsilon: 0.01,
            target: rad_target,
            initial: rad_init,
            transition,
            playback: Playback::Running,
            reduced,
            time_scale,
            max_dt,
            now,
        });
        any_active |= a_rad;

        // 3. Padding
        let mut pad_target = [0.0; MAX_CHANNELS];
        target.padding.to_channels(&mut pad_target);
        let pad_init = initial.map(|s| {
            let mut ch = [0.0; MAX_CHANNELS];
            s.padding.to_channels(&mut ch);
            ch
        });
        let (pad_out, _, a1) = self.padding.update(StepParams {
            channels: 4,
            epsilon: 0.01,
            target: pad_target,
            initial: pad_init,
            transition,
            playback: Playback::Running,
            reduced,
            time_scale,
            max_dt,
            now,
        });
        any_active |= a1;

        // 4. Margin
        let mut margin_target = [0.0; MAX_CHANNELS];
        target.margin.to_channels(&mut margin_target);
        let margin_init = initial.map(|s| {
            let mut ch = [0.0; MAX_CHANNELS];
            s.margin.to_channels(&mut ch);
            ch
        });
        let (margin_out, _, a_margin) = self.margin.update(StepParams {
            channels: 4,
            epsilon: 0.01,
            target: margin_target,
            initial: margin_init,
            transition,
            playback: Playback::Running,
            reduced,
            time_scale,
            max_dt,
            now,
        });
        any_active |= a_margin;

        // 3. Background color
        let bg_fallback = if self.bg.initialized {
            self.bg.pos
        } else {
            let mut ch = [0.0; MAX_CHANNELS];
            if let Some(c) = target.background {
                c.to_channels(&mut ch);
            }
            ch
        };
        let bg_target = pack_color_opt(target.background, bg_fallback);
        let bg_init = initial.map(|s| pack_color_opt(s.background, bg_target));
        // If animating from `None -> Some(c)`, seed RGB from `c` with alpha 0 so it fades cleanly.
        if self.bg.initialized && !self.has_bg && target.background.is_some() {
            self.bg.pos[0] = bg_target[0];
            self.bg.pos[1] = bg_target[1];
            self.bg.pos[2] = bg_target[2];
            self.bg.pos[3] = 0.0;
        }
        let (bg_out, _, a2) = self.bg.update(StepParams {
            channels: 4,
            epsilon: Color::epsilon(),
            target: bg_target,
            initial: bg_init,
            transition,
            playback: Playback::Running,
            reduced,
            time_scale,
            max_dt,
            now,
        });
        self.has_bg = target.background.is_some() || bg_out[3] > 0.001;
        any_active |= a2;

        // 4. Border
        let border_fallback = if self.border.initialized {
            self.border.pos
        } else {
            pack_line_opt(target.border, [0.0; MAX_CHANNELS])
        };
        let border_target = pack_line_opt(target.border, border_fallback);
        let border_init = initial.map(|s| pack_line_opt(s.border, border_target));
        if self.border.initialized && !self.has_border && target.border.is_some() {
            self.border.pos = border_target;
            self.border.pos[4] = 0.0;
        }
        let (border_out, _, a3) = self.border.update(StepParams {
            channels: 5,
            epsilon: Color::epsilon(),
            target: border_target,
            initial: border_init,
            transition,
            playback: Playback::Running,
            reduced,
            time_scale,
            max_dt,
            now,
        });
        self.has_border = target.border.is_some() || border_out[4] > 0.001;
        any_active |= a3;

        // 5. Shadow
        let shadow_fallback = if self.shadow.initialized {
            self.shadow.pos
        } else {
            pack_shadow_opt(target.shadow, [0.0; MAX_CHANNELS])
        };
        let shadow_target = pack_shadow_opt(target.shadow, shadow_fallback);
        let shadow_init = initial.map(|s| pack_shadow_opt(s.shadow, shadow_target));
        if self.shadow.initialized && !self.has_shadow && target.shadow.is_some() {
            self.shadow.pos = shadow_target;
            self.shadow.pos[5] = 0.0;
        }
        let (shadow_out, _, a4) = self.shadow.update(StepParams {
            channels: 6,
            epsilon: Color::epsilon(),
            target: shadow_target,
            initial: shadow_init,
            transition,
            playback: Playback::Running,
            reduced,
            time_scale,
            max_dt,
            now,
        });
        self.has_shadow = target.shadow.is_some() || shadow_out[5] > 0.001;
        any_active |= a4;

        // 6. Focus ring
        let ring_fallback = if self.ring.initialized {
            self.ring.pos
        } else {
            pack_line_opt(target.ring, [0.0; MAX_CHANNELS])
        };
        let ring_target = pack_line_opt(target.ring, ring_fallback);
        let ring_init = initial.map(|s| pack_line_opt(s.ring, ring_target));
        if self.ring.initialized && !self.has_ring && target.ring.is_some() {
            self.ring.pos = ring_target;
            self.ring.pos[4] = 0.0;
        }
        let (ring_out, _, a5) = self.ring.update(StepParams {
            channels: 5,
            epsilon: Color::epsilon(),
            target: ring_target,
            initial: ring_init,
            transition,
            playback: Playback::Running,
            reduced,
            time_scale,
            max_dt,
            now,
        });
        self.has_ring = target.ring.is_some() || ring_out[4] > 0.001;
        any_active |= a5;

        self.initialized = true;

        let mut out = target;
        out.offset = (geom_out[0], geom_out[1]);
        out.opacity = geom_out[2].clamp(0.0, 1.0);
        out.gap = geom_out[3].max(0.0);
        if matches!(target.width, Sizing::Fixed(_)) {
            out.width = Sizing::Fixed(geom_out[4].max(0.0));
        }
        if matches!(target.height, Sizing::Fixed(_)) {
            out.height = Sizing::Fixed(geom_out[5].max(0.0));
        }
        out.radius = Corners::from_channels(&rad_out);
        out.padding = Edges::from_channels(&pad_out);
        out.margin = Edges::from_channels(&margin_out);
        out.background = if self.has_bg {
            Some(Color::from_channels(&bg_out))
        } else {
            None
        };
        out.border = if self.has_border {
            Some((
                border_out[0].max(0.0),
                Color {
                    r: border_out[1].clamp(0.0, 1.0),
                    g: border_out[2].clamp(0.0, 1.0),
                    b: border_out[3].clamp(0.0, 1.0),
                    a: border_out[4].clamp(0.0, 1.0),
                },
            ))
        } else {
            None
        };
        out.shadow = if self.has_shadow {
            Some(Shadow::from_channels(&shadow_out))
        } else {
            None
        };
        out.ring = if self.has_ring {
            Some((
                ring_out[0].max(0.0),
                Color {
                    r: ring_out[1].clamp(0.0, 1.0),
                    g: ring_out[2].clamp(0.0, 1.0),
                    b: ring_out[3].clamp(0.0, 1.0),
                    a: ring_out[4].clamp(0.0, 1.0),
                },
            ))
        } else {
            None
        };

        (out, any_active)
    }
}

/// A CPUI container whose visual and numeric style properties smoothly animate with
/// physics ([`Spring`](crate::Spring) or [`Tween`](crate::Tween)) across state changes,
/// initial mount, hover, press, and focus.
///
/// Created with [`MotionUiExt::motion_container`](crate::MotionUiExt::motion_container),
/// [`motion_row`](crate::MotionUiExt::motion_row), [`motion_column`](crate::MotionUiExt::motion_column),
/// [`motion_stack`](crate::MotionUiExt::motion_stack), or [`motion_card`](crate::MotionUiExt::motion_card).
#[must_use = "a motion container is placed by `children` or `children_with_response`"]
pub struct MotionContainer<'u, 'a, K: Hash> {
    ui: &'u mut Ui<'a>,
    key: K,
    style: Style,
    initial: Option<Style>,
    hover_style: Option<Style>,
    press_style: Option<Style>,
    focus_style: Option<Style>,
    transition: Transition,
    disabled: bool,
    text_color: Option<Color>,
    text_size: Option<f32>,
    reduced: Option<ReducedMotion>,
}

impl<'u, 'a, K: Hash> MotionContainer<'u, 'a, K> {
    pub(crate) fn new(ui: &'u mut Ui<'a>, key: K, style: Style) -> Self {
        Self {
            ui,
            key,
            style,
            initial: None,
            hover_style: None,
            press_style: None,
            focus_style: None,
            transition: crate::transition::MotionConfig::current().default_transition,
            disabled: false,
            text_color: None,
            text_size: None,
            reduced: None,
        }
    }

    /// Sets the [`Transition`] driving style changes.
    pub fn transition(mut self, transition: impl Into<Transition>) -> Self {
        self.transition = transition.into();
        self
    }

    /// Sets the starting style on initial mount (enabling automatic enter animations).
    pub fn initial(mut self, f: impl FnOnce(Style) -> Style) -> Self {
        self.initial = Some(f(self.style));
        self
    }

    /// Sets the target style while hovered (animated with [`transition`](Self::transition)).
    pub fn while_hover(mut self, f: impl FnOnce(Style) -> Style) -> Self {
        self.hover_style = Some(f(self.style));
        self
    }

    /// Sets the target style while pressed (takes priority over [`while_hover`](Self::while_hover)).
    pub fn while_press(mut self, f: impl FnOnce(Style) -> Style) -> Self {
        self.press_style = Some(f(self.style));
        self
    }

    /// Sets the target style while focused.
    pub fn while_focus(mut self, f: impl FnOnce(Style) -> Style) -> Self {
        self.focus_style = Some(f(self.style));
        self
    }

    /// Overrides the reduced-motion policy.
    pub fn reduced_motion(mut self, policy: ReducedMotion) -> Self {
        self.reduced = Some(policy);
        self
    }

    /// Replaces the base [`Style`].
    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }

    /// Sets width.
    pub fn w(mut self, width: impl Into<Sizing>) -> Self {
        self.style = self.style.w(width);
        self
    }

    /// Sets height.
    pub fn h(mut self, height: impl Into<Sizing>) -> Self {
        self.style = self.style.h(height);
        self
    }

    /// Sets width and height.
    pub fn size(mut self, width: impl Into<Sizing>, height: impl Into<Sizing>) -> Self {
        self.style = self.style.size(width, height);
        self
    }

    /// Fills remaining width.
    pub fn w_fill(mut self) -> Self {
        self.style = self.style.w_fill();
        self
    }

    /// Fills remaining height.
    pub fn h_fill(mut self) -> Self {
        self.style = self.style.h_fill();
        self
    }

    /// Fills remaining width and height.
    pub fn fill(mut self) -> Self {
        self.style = self.style.fill();
        self
    }

    /// Sets uniform padding.
    pub fn p(mut self, padding: impl Length) -> Self {
        self.style = self.style.p(padding);
        self
    }

    /// Sets horizontal padding.
    pub fn px(mut self, padding: impl Length) -> Self {
        self.style = self.style.px(padding);
        self
    }

    /// Sets vertical padding.
    pub fn py(mut self, padding: impl Length) -> Self {
        self.style = self.style.py(padding);
        self
    }

    /// Sets edge padding.
    pub fn padding(mut self, padding: Edges) -> Self {
        self.style = self.style.padding(padding);
        self
    }

    /// Sets uniform outer margin.
    pub fn m(mut self, margin: impl Length) -> Self {
        self.style = self.style.m(margin);
        self
    }

    /// Sets horizontal outer margin.
    pub fn mx(mut self, margin: impl Length) -> Self {
        self.style = self.style.mx(margin);
        self
    }

    /// Sets vertical outer margin.
    pub fn my(mut self, margin: impl Length) -> Self {
        self.style = self.style.my(margin);
        self
    }

    /// Sets per-edge outer margin.
    pub fn margin(mut self, margin: Edges) -> Self {
        self.style = self.style.margin(margin);
        self
    }

    /// Sets spacing between children.
    pub fn gap(mut self, gap: impl Length) -> Self {
        self.style = self.style.gap(gap);
        self
    }

    /// Centers children both ways.
    pub fn center(mut self) -> Self {
        self.style = self.style.center();
        self
    }

    /// Sets background color.
    pub fn bg(mut self, color: Color) -> Self {
        self.style = self.style.bg(color);
        self
    }

    /// Sets uniform corner radius.
    pub fn rounded(mut self, radius: impl Length) -> Self {
        self.style = self.style.rounded(radius);
        self
    }

    /// Sets per-corner radii.
    pub fn rounded_corners(mut self, radius: impl Into<Corners>) -> Self {
        self.style.radius = radius.into();
        self
    }

    /// Rounds the top two corners.
    pub fn rounded_t(mut self, radius: impl Length) -> Self {
        self.style = self.style.rounded_t(radius);
        self
    }

    /// Rounds the bottom two corners.
    pub fn rounded_b(mut self, radius: impl Length) -> Self {
        self.style = self.style.rounded_b(radius);
        self
    }

    /// Rounds the left two corners.
    pub fn rounded_l(mut self, radius: impl Length) -> Self {
        self.style = self.style.rounded_l(radius);
        self
    }

    /// Rounds the right two corners.
    pub fn rounded_r(mut self, radius: impl Length) -> Self {
        self.style = self.style.rounded_r(radius);
        self
    }

    /// Sets border width and color.
    pub fn border(mut self, width: impl Length, color: Color) -> Self {
        self.style = self.style.border(width, color);
        self
    }

    /// Sets drop shadow.
    pub fn shadow(mut self, blur: impl Length, offset: impl Length, color: Color) -> Self {
        self.style = self.style.shadow(blur, offset, color);
        self
    }

    /// Sets focus ring.
    pub fn ring(mut self, width: impl Length, color: Color) -> Self {
        self.style = self.style.ring(width, color);
        self
    }

    /// Sets subtree opacity.
    pub fn opacity(mut self, opacity: f32) -> Self {
        self.style = self.style.opacity(opacity);
        self
    }

    /// Sets visual offset.
    pub fn offset(mut self, x: impl Length, y: impl Length) -> Self {
        self.style = self.style.offset(x, y);
        self
    }

    /// Clips children to bounds.
    pub fn overflow_hidden(mut self) -> Self {
        self.style = self.style.overflow_hidden();
        self
    }

    /// Disables widgets inside when `disabled` is true.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled |= disabled;
        self
    }

    /// Sets inherited text color.
    pub fn text_color(mut self, color: Color) -> Self {
        self.text_color = Some(color);
        self
    }

    /// Sets inherited text size.
    pub fn text_size(mut self, size: impl Length) -> Self {
        self.text_size = Some(size.px());
        self
    }

    /// Conditionally transforms the builder.
    pub fn when(self, condition: bool, f: impl FnOnce(Self) -> Self) -> Self {
        if condition { f(self) } else { self }
    }

    /// Applies an initial entrance transform from a [`MotionSpec`](crate::MotionSpec)
    /// (or built-in `Effect` when the `effects` feature is enabled).
    pub fn enter(self, spec: impl Into<crate::MotionSpec>) -> Self {
        let start = spec.into().start_transform();
        self.initial(|s| start.apply_to_style(s))
    }

    /// Hover elevation card motion: smoothly lifts `-3 px` with a deeper shadow on hover
    /// and settles back down when pressed.
    ///
    /// Requires the `effects` Cargo feature.
    #[cfg(feature = "effects")]
    pub fn hover_lift(self) -> Self {
        let shadow_color = self.ui.theme().shadow;
        self.transition(crate::effects::springs::m3_fast_spatial())
            .while_hover(|s| s.offset(0, -3).shadow(20, 6, shadow_color))
            .while_press(|s| s.offset(0, 0).shadow(8, 1, shadow_color))
    }

    /// Tactile button press motion: subtle `-1 px` hover lift and crisp `+1.5 px` press dip
    /// with a fast tap spring.
    ///
    /// Requires the `effects` Cargo feature.
    #[cfg(feature = "effects")]
    pub fn tactile(self) -> Self {
        self.transition(crate::effects::springs::button_tap())
            .while_hover(|s| s.offset(0, -1))
            .while_press(|s| s.offset(0, 1.5))
    }

    /// Rightward hover nudge (ideal for links, chevrons, and action rows).
    ///
    /// Requires the `effects` Cargo feature.
    #[cfg(feature = "effects")]
    pub fn nudge_right(self, distance: f32) -> Self {
        self.transition(crate::effects::springs::button_tap())
            .while_hover(|s| s.offset(distance, 0))
    }

    /// Leftward hover nudge (ideal for back buttons and breadcrumbs).
    ///
    /// Requires the `effects` Cargo feature.
    #[cfg(feature = "effects")]
    pub fn nudge_left(self, distance: f32) -> Self {
        self.transition(crate::effects::springs::button_tap())
            .while_hover(|s| s.offset(-distance, 0))
    }

    /// Upward hover nudge (ideal for icon buttons and floating chips).
    ///
    /// Requires the `effects` Cargo feature.
    #[cfg(feature = "effects")]
    pub fn nudge_up(self, distance: f32) -> Self {
        self.transition(crate::effects::springs::button_tap())
            .while_hover(|s| s.offset(0, -distance))
    }

    /// Soft hover & press highlight tint using the active theme's accent color.
    ///
    /// Requires the `effects` Cargo feature.
    #[cfg(feature = "effects")]
    pub fn hover_highlight(self) -> Self {
        let accent = self.ui.theme().accent;
        self.transition(crate::effects::springs::m3_fast_effects())
            .while_hover(|s| s.bg(accent.alpha(0.10)).border(1, accent.alpha(0.35)))
            .while_press(|s| s.bg(accent.alpha(0.18)).border(1, accent.alpha(0.55)))
    }

    /// Places the container and its children.
    pub fn children<R>(self, f: impl FnOnce(&mut Ui<'a>) -> R) -> R {
        self.children_with_response(f).0
    }

    /// Places the container, returning both `f`'s result and its [`Response`].
    pub fn children_with_response<R>(self, f: impl FnOnce(&mut Ui<'a>) -> R) -> (R, Response) {
        let now = self.ui.elapsed().as_secs_f64();
        let theme = self.ui.theme();
        let (reduced, time_scale, max_dt) = resolve_runtime_settings(&theme, self.reduced);

        let (animated_style, active) = self.ui.local_mut(
            ("__cpui_motion_container", &self.key),
            StyleMotionSlot::default,
            |slot| {
                let mut target = self.style;
                if !self.disabled {
                    if slot.focused
                        && let Some(s) = self.focus_style
                    {
                        target = s;
                    }
                    if slot.hovered
                        && let Some(s) = self.hover_style
                    {
                        target = s;
                    }
                    if slot.pressed
                        && let Some(s) = self.press_style
                    {
                        target = s;
                    }
                }
                slot.step(
                    target,
                    self.initial,
                    self.transition,
                    reduced,
                    time_scale,
                    max_dt,
                    now,
                )
            },
        );

        if active {
            self.ui.request_repaint();
        }

        let mut container = self.ui.container(animated_style).disabled(self.disabled);
        if let Some(c) = self.text_color {
            container = container.text_color(c);
        }
        if let Some(sz) = self.text_size {
            container = container.text_size(sz);
        }
        let (result, response) = container.children_with_response(f);

        let has_interactive_looks =
            self.hover_style.is_some() || self.press_style.is_some() || self.focus_style.is_some();
        if has_interactive_looks {
            let state_changed = self.ui.local_mut(
                ("__cpui_motion_container", &self.key),
                StyleMotionSlot::default,
                |slot| {
                    let prev = (slot.hovered, slot.pressed, slot.focused);
                    slot.hovered = response.hovered();
                    slot.pressed = response.pressed();
                    slot.focused = response.focused();
                    prev != (slot.hovered, slot.pressed, slot.focused)
                },
            );
            if state_changed {
                self.ui.request_repaint();
            }
        }

        (result, response)
    }
}
