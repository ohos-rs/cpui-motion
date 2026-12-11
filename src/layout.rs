//! Layout animations: FLIP position transitions, shared-element rect following,
//! and spring/tween collapsible reveals.

use std::hash::Hash;

use cpui::{Align, Color, Direction, Edges, Inset, Length, Rect, Response, Sizing, Style, Ui};

use crate::animatable::{Animatable, MAX_CHANNELS};
use crate::engine::{ChannelEngine, StepParams, resolve_runtime_settings};
use crate::transition::{Playback, ReducedMotion, Transition};

// ---------------------------------------------------------------------------
// FLIP Layout Animation
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, Default)]
struct FlipSlot {
    has_prev: bool,
    prev_x: f32,
    prev_y: f32,
    engine: ChannelEngine,
}

impl FlipSlot {
    fn step(
        &mut self,
        layout_rect: Rect,
        transition: Transition,
        reduced: bool,
        time_scale: f32,
        max_dt: Option<f32>,
        now: f64,
    ) -> ((f32, f32), bool) {
        let valid = layout_rect.w > 0.0 || layout_rect.h > 0.0;
        let zero = [0.0; MAX_CHANNELS];

        if !self.engine.initialized {
            self.engine = ChannelEngine::settled_at(2, zero, now);
        }

        if valid {
            if self.has_prev {
                let dx_layout = layout_rect.x - self.prev_x;
                let dy_layout = layout_rect.y - self.prev_y;
                if dx_layout.abs() > 0.5 || dy_layout.abs() > 0.5 {
                    if reduced {
                        self.engine.jump_to(2, zero, now);
                    } else {
                        // Invert: shift the in-flight offset by -delta while preserving velocity!
                        self.engine.pos[0] -= dx_layout;
                        self.engine.pos[1] -= dy_layout;
                        self.engine.start[0] = self.engine.pos[0];
                        self.engine.start[1] = self.engine.pos[1];
                        self.engine.emitted[0] = self.engine.pos[0];
                        self.engine.emitted[1] = self.engine.pos[1];
                        self.engine.target = zero;
                        self.engine.elapsed = 0.0;
                        self.engine.delay_remaining = transition.configured_delay().as_secs_f64();
                        self.engine.last_transition = transition;
                        self.engine.last_now = now;
                        self.engine.last_emit_time = now;
                        self.engine.active = true;
                    }
                }
            }
            self.prev_x = layout_rect.x;
            self.prev_y = layout_rect.y;
            self.has_prev = true;
        }

        let (emitted, _, active) = self.engine.update(StepParams {
            channels: 2,
            epsilon: 0.05,
            target: zero,
            initial: None,
            transition,
            playback: Playback::Running,
            reduced,
            time_scale,
            max_dt,
            now,
        });

        ((emitted[0], emitted[1]), active)
    }
}

/// Low-level FLIP primitive: tracks an element's un-offset layout `rect` across frames
/// and returns the visual `(dx, dy)` offset animating smoothly back to `(0.0, 0.0)`
/// whenever its layout origin changes.
///
/// Pass the [`Response::rect`] of an **un-offset** outer wrapper so the offset does not
/// feed back into the measured layout position (or use [`FlipBuilder`], which manages
/// the outer layout anchor automatically).
pub fn flip_rect<K: Hash>(
    ui: &mut Ui<'_>,
    key: K,
    rect: Rect,
    transition: impl Into<Transition>,
) -> (f32, f32) {
    let transition = transition.into();
    let now = ui.elapsed().as_secs_f64();
    let theme = ui.theme();
    let (reduced, time_scale, max_dt) = resolve_runtime_settings(&theme, None);
    let (offset, active) = ui.local_mut(("__cpui_motion_flip", key), FlipSlot::default, |slot| {
        slot.step(rect, transition, reduced, time_scale, max_dt, now)
    });
    if active {
        ui.request_repaint();
    }
    offset
}

/// Builder for a FLIP-animated container created by [`MotionUiExt::flip`](crate::MotionUiExt::flip).
///
/// When siblings reorder, insert, or remove, this container smoothly glides from its
/// previous layout origin to its new one using `transition` without disturbing sibling
/// layout bounds.
#[must_use = "a FLIP container is placed by `children` or `children_with_response`"]
pub struct FlipBuilder<'u, 'a, K: Hash> {
    ui: &'u mut Ui<'a>,
    key: K,
    style: Style,
    transition: Transition,
    reduced: Option<ReducedMotion>,
}

impl<'u, 'a, K: Hash> FlipBuilder<'u, 'a, K> {
    pub(crate) fn new(ui: &'u mut Ui<'a>, key: K, transition: Transition) -> Self {
        Self {
            ui,
            key,
            style: Style::column(),
            transition,
            reduced: None,
        }
    }

    /// Sets the container's base [`Style`].
    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }

    /// Sets width sizing.
    pub fn w(mut self, width: impl Into<Sizing>) -> Self {
        self.style = self.style.w(width);
        self
    }

    /// Sets height sizing.
    pub fn h(mut self, height: impl Into<Sizing>) -> Self {
        self.style = self.style.h(height);
        self
    }

    /// Sets width and height.
    pub fn size(mut self, width: impl Into<Sizing>, height: impl Into<Sizing>) -> Self {
        self.style = self.style.size(width, height);
        self
    }

    /// Fills available width.
    pub fn w_fill(mut self) -> Self {
        self.style = self.style.w_fill();
        self
    }

    /// Fills available height.
    pub fn h_fill(mut self) -> Self {
        self.style = self.style.h_fill();
        self
    }

    /// Sets uniform padding.
    pub fn p(mut self, padding: impl Length) -> Self {
        self.style = self.style.p(padding);
        self
    }

    /// Sets spacing between children.
    pub fn gap(mut self, gap: impl Length) -> Self {
        self.style = self.style.gap(gap);
        self
    }

    /// Sets layout direction to row.
    pub fn flex_row(mut self) -> Self {
        self.style = self.style.flex_row();
        self
    }

    /// Sets background color.
    pub fn bg(mut self, color: Color) -> Self {
        self.style = self.style.bg(color);
        self
    }

    /// Sets corner radius.
    pub fn rounded(mut self, radius: impl Length) -> Self {
        self.style = self.style.rounded(radius);
        self
    }

    /// Sets border width and color.
    pub fn border(mut self, width: impl Length, color: Color) -> Self {
        self.style = self.style.border(width, color);
        self
    }

    /// Sets grid column span.
    pub fn col_span(mut self, columns: u32) -> Self {
        self.style = self.style.col_span(columns);
        self
    }

    /// Sets opacity.
    pub fn opacity(mut self, opacity: f32) -> Self {
        self.style = self.style.opacity(opacity);
        self
    }

    /// Overrides the reduced-motion policy.
    pub fn reduced_motion(mut self, policy: ReducedMotion) -> Self {
        self.reduced = Some(policy);
        self
    }

    /// Places the FLIP container and its children.
    pub fn children<R>(self, f: impl FnOnce(&mut Ui<'a>) -> R) -> R {
        self.children_with_response(f).0
    }

    /// Places the FLIP container, returning both `f`'s result and the inner container's [`Response`].
    pub fn children_with_response<R>(self, f: impl FnOnce(&mut Ui<'a>) -> R) -> (R, Response) {
        let now = self.ui.elapsed().as_secs_f64();
        let theme = self.ui.theme();
        let (reduced, time_scale, max_dt) = resolve_runtime_settings(&theme, self.reduced);

        // Read the previous pass's measured layout rect from our slot.
        let prev_rect =
            self.ui.local_mut(("__cpui_motion_flip_rect", &self.key), Rect::default, |r| {
                *r
            });
        let (flip_offset, active) = self.ui.local_mut(
            ("__cpui_motion_flip_slot", &self.key),
            FlipSlot::default,
            |slot| slot.step(prev_rect, self.transition, reduced, time_scale, max_dt, now),
        );
        if active {
            self.ui.request_repaint();
        }

        // Split outer layout anchor (un-offset!) from inner visual box (offset by FLIP delta).
        let outer_style = Style {
            direction: Direction::Column,
            width: self.style.width,
            height: self.style.height,
            min_width: self.style.min_width,
            max_width: self.style.max_width,
            min_height: self.style.min_height,
            max_height: self.style.max_height,
            align_self: self.style.align_self,
            justify_self: self.style.justify_self,
            aspect_ratio: self.style.aspect_ratio,
            layout_priority: self.style.layout_priority,
            col_span: self.style.col_span,
            margin: self.style.margin,
            absolute: self.style.absolute,
            inset: self.style.inset,
            ..Style::default()
        };

        let inner_w = match self.style.width {
            Sizing::Fit => Sizing::Fit,
            _ => Sizing::FILL,
        };
        let inner_h = match self.style.height {
            Sizing::Fit => Sizing::Fit,
            _ => Sizing::FILL,
        };
        let inner_style = Style {
            width: inner_w,
            height: inner_h,
            align_self: None,
            justify_self: None,
            aspect_ratio: None,
            layout_priority: 0.0,
            col_span: 1,
            margin: Edges::default(),
            absolute: false,
            inset: Inset::default(),
            offset: (
                self.style.offset.0 + flip_offset.0,
                self.style.offset.1 + flip_offset.1,
            ),
            ..self.style
        };

        let ((result, inner_resp), outer_resp) = self
            .ui
            .container(outer_style)
            .children_with_response(|ui| ui.container(inner_style).children_with_response(f));

        // Store the outer anchor's true un-offset layout rect for the next pass/frame.
        let measured = outer_resp.rect();
        if measured.w > 0.0 || measured.h > 0.0 {
            self.ui.local_mut(("__cpui_motion_flip_rect", &self.key), Rect::default, |r| {
                *r = measured
            });
            // If layout shifted compared to what we used to compute `flip_offset` above,
            // request a repaint so the FLIP transition starts immediately even without input.
            if (prev_rect.w > 0.0 || prev_rect.h > 0.0)
                && ((measured.x - prev_rect.x).abs() > 0.5
                    || (measured.y - prev_rect.y).abs() > 0.5)
            {
                self.ui.request_repaint();
            }
        }

        (result, inner_resp)
    }
}

// ---------------------------------------------------------------------------
// Shared-Element Rect Follower (`layoutId` / NSH `View::follow`)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, Default)]
struct FollowSlot {
    has_rect: bool,
    engine: ChannelEngine,
}

/// Smoothly follows an active target [`Rect`] across frames — ideal for shared-element
/// sliding tab indicators, active selection pills, and focus highlights (inspired by
/// Framer Motion's `layoutId` and NSH's `View::follow`).
///
/// Snaps immediately on the first non-empty rectangle (avoiding flying in from `(0, 0)`),
/// then smoothly animates `(x, y, w, h)` whenever `target` moves or resizes.
pub fn follow_rect<K: Hash>(
    ui: &mut Ui<'_>,
    key: K,
    target: Option<Rect>,
    transition: impl Into<Transition>,
) -> Option<Rect> {
    let valid_target = target.filter(|r| r.w > 0.0 && r.h > 0.0);
    let transition = transition.into();
    let now = ui.elapsed().as_secs_f64();
    let theme = ui.theme();
    let (reduced, time_scale, max_dt) = resolve_runtime_settings(&theme, None);

    let (rect, active) = ui.local_mut(
        ("__cpui_motion_follow_rect", key),
        FollowSlot::default,
        |slot| {
            let Some(rect) = valid_target else {
                if !slot.has_rect {
                    return (None, false);
                }
                return (Some(Rect::from_channels(&slot.engine.emitted)), false);
            };
            let mut ch = [0.0; MAX_CHANNELS];
            rect.to_channels(&mut ch);
            if !slot.has_rect {
                slot.has_rect = true;
                slot.engine = ChannelEngine::settled_at(Rect::CHANNELS, ch, now);
                return (Some(rect), false);
            }
            let (emitted, _, active) = slot.engine.update(StepParams {
                channels: Rect::CHANNELS,
                epsilon: 0.05,
                target: ch,
                initial: None,
                transition,
                playback: Playback::Running,
                reduced,
                time_scale,
                max_dt,
                now,
            });
            (Some(Rect::from_channels(&emitted)), active)
        },
    );

    if active {
        ui.request_repaint();
    }
    rect
}

// ---------------------------------------------------------------------------
// Collapsible Reveal Animation (Vertical / Horizontal)
// ---------------------------------------------------------------------------

/// Axis along which [`RevealBuilder`] expands and collapses content.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum RevealAxis {
    /// Expands height from `0` to natural height.
    #[default]
    Vertical,
    /// Expands width from `0` to natural width.
    Horizontal,
}

#[derive(Debug, Clone, Copy, Default)]
struct RevealSlot {
    natural: f32,
    engine: ChannelEngine,
}

/// Builder for a spring- or tween-driven collapsible reveal created by
/// [`MotionUiExt::reveal`](crate::MotionUiExt::reveal).
///
/// Measures its content's natural size, clips cleanly while opening or closing,
/// keeps children mounted until fully closed, and drops the clipping wrapper once
/// settled open so dynamic content can resize freely.
#[must_use = "a reveal is placed by `children`"]
pub struct RevealBuilder<'u, 'a, K: Hash> {
    ui: &'u mut Ui<'a>,
    key: K,
    open: bool,
    transition: Transition,
    axis: RevealAxis,
    fade: bool,
    animate_on_mount: bool,
    padding: Edges,
    gap: f32,
    cross: Align,
    reduced: Option<ReducedMotion>,
}

impl<'u, 'a, K: Hash> RevealBuilder<'u, 'a, K> {
    pub(crate) fn new(ui: &'u mut Ui<'a>, key: K, open: bool, transition: Transition) -> Self {
        Self {
            ui,
            key,
            open,
            transition,
            axis: RevealAxis::Vertical,
            fade: false,
            animate_on_mount: false,
            padding: Edges::default(),
            gap: 0.0,
            cross: Align::Start,
            reduced: None,
        }
    }

    /// Sets the reveal axis ([`RevealAxis::Vertical`] by default).
    pub fn axis(mut self, axis: RevealAxis) -> Self {
        self.axis = axis;
        self
    }

    /// Expands horizontally instead of vertically.
    pub fn horizontal(mut self) -> Self {
        self.axis = RevealAxis::Horizontal;
        self
    }

    /// Also fades opacity in proportion to reveal progress.
    pub fn fade(mut self, fade: bool) -> Self {
        self.fade = fade;
        self
    }

    /// Plays the opening reveal on initial mount if `open` is `true` (`false` by default).
    pub fn animate_on_mount(mut self, animate: bool) -> Self {
        self.animate_on_mount = animate;
        self
    }

    /// Sets padding on the inner body container.
    pub fn p(mut self, padding: impl Length) -> Self {
        self.padding = Edges::all(padding);
        self
    }

    /// Sets padding edges on the inner body container.
    pub fn padding(mut self, padding: Edges) -> Self {
        self.padding = padding;
        self
    }

    /// Sets spacing between children inside the reveal body.
    pub fn gap(mut self, gap: impl Length) -> Self {
        self.gap = gap.px();
        self
    }

    /// Overrides the reduced-motion policy.
    pub fn reduced_motion(mut self, policy: ReducedMotion) -> Self {
        self.reduced = Some(policy);
        self
    }

    /// Places the reveal and runs `f` while open or still collapsing.
    ///
    /// Returns `Some(R)` while mounted and `None` once fully collapsed.
    pub fn children<R>(self, f: impl FnOnce(&mut Ui<'a>) -> R) -> Option<R> {
        let now = self.ui.elapsed().as_secs_f64();
        let theme = self.ui.theme();
        let (reduced, time_scale, max_dt) = resolve_runtime_settings(&theme, self.reduced);

        let target_val = if self.open { 1.0 } else { 0.0 };
        let mut target_ch = [0.0; MAX_CHANNELS];
        target_ch[0] = target_val;
        let initial_ch = if self.animate_on_mount && self.open {
            Some([0.0; MAX_CHANNELS])
        } else {
            None
        };

        let (progress, active, natural) = self.ui.local_mut(
            ("__cpui_motion_reveal", &self.key),
            RevealSlot::default,
            |slot| {
                let (emitted, _, active) = slot.engine.update(StepParams {
                    channels: 1,
                    epsilon: 0.001,
                    target: target_ch,
                    initial: initial_ch,
                    transition: self.transition,
                    playback: Playback::Running,
                    reduced,
                    time_scale,
                    max_dt,
                    now,
                });
                (emitted[0], active, slot.natural)
            },
        );

        if active {
            self.ui.request_repaint();
        }

        if !self.open && progress <= 0.001 && !active {
            return None;
        }

        let moving = !self.open || active || progress < 1.0;
        let clamped_p = progress.max(0.0);
        let opacity = if self.fade {
            progress.clamp(0.0, 1.0)
        } else {
            1.0
        };

        let body_style = match self.axis {
            RevealAxis::Vertical => {
                Style::column().w_fill().gap(self.gap).padding(self.padding).opacity(opacity)
            }
            RevealAxis::Horizontal => {
                Style::row().gap(self.gap).padding(self.padding).opacity(opacity)
            }
        };
        let mut body_style = body_style;
        body_style.cross = self.cross;

        let (result, body_resp) = if moving {
            let clip_style = match self.axis {
                RevealAxis::Vertical => {
                    Style::column().w_fill().h((natural * clamped_p).max(0.0)).overflow_hidden()
                }
                RevealAxis::Horizontal => {
                    Style::row().w((natural * clamped_p).max(0.0)).overflow_hidden()
                }
            };
            self.ui.container(clip_style).children(|ui| {
                ui.container(body_style).disabled(!self.open).children_with_response(f)
            })
        } else {
            self.ui.container(body_style).children_with_response(f)
        };

        let measured = match self.axis {
            RevealAxis::Vertical => body_resp.rect().h,
            RevealAxis::Horizontal => body_resp.rect().w,
        };
        if measured > 0.0 {
            self.ui.local_mut(
                ("__cpui_motion_reveal", &self.key),
                RevealSlot::default,
                |slot| slot.natural = measured,
            );
        }

        Some(result)
    }
}
