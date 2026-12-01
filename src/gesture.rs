//! Pointer-driven drag physics following NSH's "pointer follows the hand" discipline:
//! direct 1:1 tracking while held (with optional rubber-band over-drag resistance),
//! seamlessly handing tracked release velocity to [`Inertia`], [`Spring`], or snap detents.

use std::hash::Hash;
use std::ops::RangeInclusive;

use cpui::{Color, CursorIcon, Length, Response, Sizing, Style, Ui};

use crate::animatable::MAX_CHANNELS;
use crate::engine::{ChannelEngine, StepParams, resolve_runtime_settings};
use crate::inertia::{DEFAULT_DECELERATION, Inertia};
use crate::spring::Spring;
use crate::transition::{Playback, ReducedMotion, Transition};

/// Maximum number of inline snap detents supported without heap allocation.
pub const MAX_SNAP_POINTS: usize = 8;

/// Ring-buffer size for pointer velocity estimation (matches CPUI's `inertia.rs`).
const VELOCITY_SAMPLES: usize = 8;
/// Lookback window for velocity estimation (seconds).
const VELOCITY_HORIZON: f64 = 0.1;
/// Pause duration before lift that cancels fling velocity (seconds).
const STOP_THRESHOLD: f64 = 0.04;
/// Maximum tracked speed (logical pixels per second).
const MAX_SPEED: f32 = 12_000.0;

/// Fixed-size stack ring buffer estimating 2D pointer release velocity in logical pixels/sec.
#[derive(Debug, Clone, Copy)]
pub struct VelocityTracker {
    samples: [(f64, (f32, f32)); VELOCITY_SAMPLES],
    count: usize,
}

impl Default for VelocityTracker {
    fn default() -> Self {
        Self::new()
    }
}

impl VelocityTracker {
    /// Creates an empty [`VelocityTracker`].
    pub const fn new() -> Self {
        Self {
            samples: [(0.0, (0.0, 0.0)); VELOCITY_SAMPLES],
            count: 0,
        }
    }

    /// Clears recorded samples.
    pub fn reset(&mut self) {
        self.count = 0;
    }

    /// Records a pointer position sample at timestamp `now` (seconds).
    pub fn record(&mut self, now: f64, pos: (f32, f32)) {
        if self.count > 0 {
            let last_idx = (self.count - 1) % VELOCITY_SAMPLES;
            // Avoid overwriting with identical timestamp during multi-pass rebuilds.
            if (self.samples[last_idx].0 - now).abs() < 1e-9 {
                self.samples[last_idx].1 = pos;
                return;
            }
        }
        self.samples[self.count % VELOCITY_SAMPLES] = (now, pos);
        self.count += 1;
    }

    /// Estimates release velocity `(vx, vy)` in logical pixels per second at `now`.
    #[must_use]
    pub fn velocity(&self, now: f64) -> (f32, f32) {
        let n = self.count.min(VELOCITY_SAMPLES);
        if n < 2 {
            return (0.0, 0.0);
        }
        let newest = self.samples[(self.count - 1) % VELOCITY_SAMPLES];
        if (now - newest.0).max(0.0) > STOP_THRESHOLD {
            return (0.0, 0.0);
        }
        let mut oldest = None;
        for back in (1..n).rev() {
            let s = self.samples[(self.count - 1 - back) % VELOCITY_SAMPLES];
            if (now - s.0).max(0.0) <= VELOCITY_HORIZON {
                oldest = Some(s);
                break;
            }
        }
        let Some(oldest) = oldest else {
            return (0.0, 0.0);
        };
        let dt = newest.0 - oldest.0;
        if dt <= 1e-6 {
            return (0.0, 0.0);
        }
        let vx = (((newest.1.0 - oldest.1.0) as f64) / dt) as f32;
        let vy = (((newest.1.1 - oldest.1.1) as f64) / dt) as f32;
        (
            if vx.is_finite() {
                vx.clamp(-MAX_SPEED, MAX_SPEED)
            } else {
                0.0
            },
            if vy.is_finite() {
                vy.clamp(-MAX_SPEED, MAX_SPEED)
            } else {
                0.0
            },
        )
    }
}

/// Axes along which dragging moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum DragAxis {
    /// Free 2D dragging.
    #[default]
    Both,
    /// Horizontal dragging only.
    X,
    /// Vertical dragging only.
    Y,
}

/// Physics behavior after a drag is released.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DragRelease {
    /// Stays where dropped (springs back inside bounds if over-dragged).
    Stay {
        /// Spring used to pull back into bounds if over-dragged.
        bounds_spring: Spring,
    },
    /// Springs toward `target` preserving exact release velocity.
    SpringTo {
        /// Resting target `(x, y)`.
        target: (f32, f32),
        /// Spring parameters.
        spring: Spring,
    },
    /// Coasts with closed-form [`Inertia`] decay, respecting drag bounds and bounce.
    Inertia(Inertia),
    /// Projects landing position from velocity and springs to the closest detent point.
    Snap {
        /// Up to [`MAX_SNAP_POINTS`] `(x, y)` detents stored inline.
        points: [(f32, f32); MAX_SNAP_POINTS],
        /// Number of active detents.
        len: usize,
        /// Spring used to settle onto the selected detent.
        spring: Spring,
        /// Deceleration used to project natural landing position before choosing a detent.
        projection_deceleration: f32,
    },
}

impl Default for DragRelease {
    fn default() -> Self {
        Self::SpringTo {
            target: (0.0, 0.0),
            spring: Spring::snappy(),
        }
    }
}

/// Configuration for [`DraggableBuilder`] and [`update_drag`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DragConfig {
    /// Allowed drag axes.
    pub axis: DragAxis,
    /// Optional horizontal bounds `(min, max)`.
    pub bounds_x: Option<(f32, f32)>,
    /// Optional vertical bounds `(min, max)`.
    pub bounds_y: Option<(f32, f32)>,
    /// Rubber-band resistance outside bounds (`0.0` = hard wall, `0.35` = soft elastic, `1.0` = unconstrained).
    pub elastic: f32,
    /// Release physics behavior.
    pub release: DragRelease,
    /// Automatically show `Grab` / `Grabbing` pointer cursor.
    pub grab_cursor: bool,
    /// Optional reduced-motion override.
    pub reduced_motion: Option<ReducedMotion>,
}

impl Default for DragConfig {
    fn default() -> Self {
        Self::new()
    }
}

impl DragConfig {
    /// Creates a free 2D drag config that springs back to `(0.0, 0.0)` on release.
    pub const fn new() -> Self {
        Self {
            axis: DragAxis::Both,
            bounds_x: None,
            bounds_y: None,
            elastic: 0.35,
            release: DragRelease::SpringTo {
                target: (0.0, 0.0),
                spring: Spring::snappy(),
            },
            grab_cursor: true,
            reduced_motion: None,
        }
    }

    /// Locks dragging to the horizontal axis.
    #[must_use]
    pub const fn lock_x(mut self) -> Self {
        self.axis = DragAxis::X;
        self
    }

    /// Locks dragging to the vertical axis.
    #[must_use]
    pub const fn lock_y(mut self) -> Self {
        self.axis = DragAxis::Y;
        self
    }

    /// Sets the drag axis.
    #[must_use]
    pub const fn axis(mut self, axis: DragAxis) -> Self {
        self.axis = axis;
        self
    }

    /// Constrains horizontal movement to `range`.
    #[must_use]
    pub fn bounds_x(mut self, range: RangeInclusive<f32>) -> Self {
        let (a, b) = range.into_inner();
        self.bounds_x = Some((a.min(b), a.max(b)));
        self
    }

    /// Constrains vertical movement to `range`.
    #[must_use]
    pub fn bounds_y(mut self, range: RangeInclusive<f32>) -> Self {
        let (a, b) = range.into_inner();
        self.bounds_y = Some((a.min(b), a.max(b)));
        self
    }

    /// Sets rubber-band over-drag factor (`0.0` = hard clamp, `0.35` = soft elastic).
    #[must_use]
    pub fn elastic(mut self, elastic: f32) -> Self {
        self.elastic = if elastic.is_finite() {
            elastic.clamp(0.0, 1.0)
        } else {
            0.0
        };
        self
    }

    /// Springs back to `(0.0, 0.0)` on release, preserving fling velocity.
    #[must_use]
    pub const fn spring_back(mut self, spring: Spring) -> Self {
        self.release = DragRelease::SpringTo {
            target: (0.0, 0.0),
            spring,
        };
        self
    }

    /// Springs to `target` on release, preserving fling velocity.
    #[must_use]
    pub const fn spring_to(mut self, target: (f32, f32), spring: Spring) -> Self {
        self.release = DragRelease::SpringTo { target, spring };
        self
    }

    /// Stays where released (springing back inside bounds if over-dragged).
    #[must_use]
    pub const fn stay(mut self) -> Self {
        self.release = DragRelease::Stay {
            bounds_spring: Spring::snappy(),
        };
        self
    }

    /// Coasts with exponential [`Inertia`] on release.
    #[must_use]
    pub const fn inertia(mut self, inertia: Inertia) -> Self {
        self.release = DragRelease::Inertia(inertia);
        self
    }

    /// Snaps horizontally to the nearest detent in `points` (up to [`MAX_SNAP_POINTS`]),
    /// factoring in throw velocity.
    #[must_use]
    pub fn snap_x(mut self, points: &[f32], spring: Spring) -> Self {
        let mut buf = [(0.0, 0.0); MAX_SNAP_POINTS];
        let len = points.len().min(MAX_SNAP_POINTS);
        for (i, &x) in points.iter().take(len).enumerate() {
            buf[i] = (x, 0.0);
        }
        self.axis = DragAxis::X;
        self.release = DragRelease::Snap {
            points: buf,
            len,
            spring,
            projection_deceleration: DEFAULT_DECELERATION,
        };
        self
    }

    /// Snaps vertically to the nearest detent in `points` (up to [`MAX_SNAP_POINTS`]).
    #[must_use]
    pub fn snap_y(mut self, points: &[f32], spring: Spring) -> Self {
        let mut buf = [(0.0, 0.0); MAX_SNAP_POINTS];
        let len = points.len().min(MAX_SNAP_POINTS);
        for (i, &y) in points.iter().take(len).enumerate() {
            buf[i] = (0.0, y);
        }
        self.axis = DragAxis::Y;
        self.release = DragRelease::Snap {
            points: buf,
            len,
            spring,
            projection_deceleration: DEFAULT_DECELERATION,
        };
        self
    }

    /// Snaps in 2D to the nearest detent in `points` (up to [`MAX_SNAP_POINTS`]).
    #[must_use]
    pub fn snap_points(mut self, points: &[(f32, f32)], spring: Spring) -> Self {
        let mut buf = [(0.0, 0.0); MAX_SNAP_POINTS];
        let len = points.len().min(MAX_SNAP_POINTS);
        buf[..len].copy_from_slice(&points[..len]);
        self.release = DragRelease::Snap {
            points: buf,
            len,
            spring,
            projection_deceleration: DEFAULT_DECELERATION,
        };
        self
    }

    /// Enables or disables automatic `Grab` / `Grabbing` cursor icons.
    #[must_use]
    pub const fn grab_cursor(mut self, enabled: bool) -> Self {
        self.grab_cursor = enabled;
        self
    }

    /// Overrides the reduced-motion policy.
    #[must_use]
    pub const fn reduced_motion(mut self, policy: ReducedMotion) -> Self {
        self.reduced_motion = Some(policy);
        self
    }
}

/// Live drag offset, velocity, and interaction state returned by [`DraggableBuilder::children`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DragState {
    /// Current horizontal offset in logical pixels.
    pub x: f32,
    /// Current vertical offset in logical pixels.
    pub y: f32,
    /// Current horizontal velocity in logical pixels per second.
    pub vx: f32,
    /// Current vertical velocity in logical pixels per second.
    pub vy: f32,
    /// `true` while the pointer is actively dragging this element.
    pub dragging: bool,
    /// `true` while post-release physics (inertia / spring / snap) is still moving.
    pub settling: bool,
    /// `true` on the frame the drag was released.
    pub just_released: bool,
}

impl Default for DragState {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            vx: 0.0,
            vy: 0.0,
            dragging: false,
            settling: false,
            just_released: false,
        }
    }
}

impl DragState {
    /// Returns `(x, y)` offset tuple.
    #[must_use]
    pub const fn offset(&self) -> (f32, f32) {
        (self.x, self.y)
    }

    /// Returns `(vx, vy)` velocity tuple.
    #[must_use]
    pub const fn velocity(&self) -> (f32, f32) {
        (self.vx, self.vy)
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct DragSlot {
    dragging: bool,
    grab_pointer: (f32, f32),
    grab_origin: (f32, f32),
    pos: (f32, f32),
    vel: (f32, f32),
    tracker: VelocityTracker,
    engine_x: ChannelEngine,
    engine_y: ChannelEngine,
    release_target: (f32, f32),
    release_transition_x: Transition,
    release_transition_y: Transition,
    settling: bool,
    initialized: bool,
}

fn apply_elastic(value: f32, bounds: Option<(f32, f32)>, elastic: f32) -> f32 {
    let Some((lo, hi)) = bounds else {
        return value;
    };
    if value < lo {
        lo - (lo - value) * elastic
    } else if value > hi {
        hi + (value - hi) * elastic
    } else {
        value
    }
}

fn clamp_opt(value: f32, bounds: Option<(f32, f32)>) -> f32 {
    match bounds {
        Some((lo, hi)) => value.clamp(lo, hi),
        None => value,
    }
}

#[derive(Debug, Clone, Copy)]
struct PointerSample {
    pressed: bool,
    pointer: Option<(f32, f32)>,
    down: bool,
    cancelled: bool,
}

impl DragSlot {
    fn step_idle(
        &mut self,
        now: f64,
        reduced: bool,
        time_scale: f32,
        max_dt: Option<f32>,
    ) -> (DragState, bool) {
        if !self.initialized {
            self.initialized = true;
            self.engine_x = ChannelEngine::settled_at(1, [0.0; MAX_CHANNELS], now);
            self.engine_y = ChannelEngine::settled_at(1, [0.0; MAX_CHANNELS], now);
        }

        if self.settling {
            let mut tx = [0.0; MAX_CHANNELS];
            let mut ty = [0.0; MAX_CHANNELS];
            tx[0] = self.release_target.0;
            ty[0] = self.release_target.1;
            let (ex, vx, ax) = self.engine_x.update(StepParams {
                channels: 1,
                epsilon: 0.05,
                target: tx,
                initial: None,
                transition: self.release_transition_x,
                playback: Playback::Running,
                reduced,
                time_scale,
                max_dt,
                now,
            });
            let (ey, vy, ay) = self.engine_y.update(StepParams {
                channels: 1,
                epsilon: 0.05,
                target: ty,
                initial: None,
                transition: self.release_transition_y,
                playback: Playback::Running,
                reduced,
                time_scale,
                max_dt,
                now,
            });
            self.pos = (ex[0], ey[0]);
            self.vel = (vx[0], vy[0]);
            self.settling = ax || ay;
        }

        let state = DragState {
            x: self.pos.0,
            y: self.pos.1,
            vx: self.vel.0,
            vy: self.vel.1,
            dragging: self.dragging,
            settling: self.settling,
            just_released: false,
        };
        (state, self.settling)
    }

    fn handle_pointer(
        &mut self,
        input: PointerSample,
        config: &DragConfig,
        now: f64,
        reduced: bool,
    ) -> (DragState, bool) {
        let mut just_released = false;

        if input.cancelled && self.dragging {
            self.dragging = false;
            self.start_release(config, (0.0, 0.0), now, reduced);
            just_released = true;
        } else if !self.dragging
            && input.pressed
            && input.down
            && let Some(p) = input.pointer
        {
            self.dragging = true;
            self.settling = false;
            self.grab_pointer = p;
            self.grab_origin = self.pos;
            self.vel = (0.0, 0.0);
            self.tracker.reset();
            self.tracker.record(now, self.pos);
        } else if self.dragging
            && input.down
            && let Some(p) = input.pointer
        {
            let raw_x = match config.axis {
                DragAxis::Both | DragAxis::X => self.grab_origin.0 + (p.0 - self.grab_pointer.0),
                DragAxis::Y => self.grab_origin.0,
            };
            let raw_y = match config.axis {
                DragAxis::Both | DragAxis::Y => self.grab_origin.1 + (p.1 - self.grab_pointer.1),
                DragAxis::X => self.grab_origin.1,
            };
            self.pos = (
                apply_elastic(raw_x, config.bounds_x, config.elastic),
                apply_elastic(raw_y, config.bounds_y, config.elastic),
            );
            self.tracker.record(now, self.pos);
            self.vel = self.tracker.velocity(now);
        } else if self.dragging && !input.down {
            self.dragging = false;
            just_released = true;
            let vel = self.tracker.velocity(now);
            self.start_release(config, vel, now, reduced);
        }

        let state = DragState {
            x: self.pos.0,
            y: self.pos.1,
            vx: self.vel.0,
            vy: self.vel.1,
            dragging: self.dragging,
            settling: self.settling,
            just_released,
        };
        (state, self.settling)
    }

    fn start_release(&mut self, config: &DragConfig, vel: (f32, f32), now: f64, reduced: bool) {
        let vx = match config.axis {
            DragAxis::Both | DragAxis::X => vel.0,
            DragAxis::Y => 0.0,
        };
        let vy = match config.axis {
            DragAxis::Both | DragAxis::Y => vel.1,
            DragAxis::X => 0.0,
        };
        self.vel = (vx, vy);

        let mut px = [0.0; MAX_CHANNELS];
        let mut py = [0.0; MAX_CHANNELS];
        px[0] = self.pos.0;
        py[0] = self.pos.1;
        let mut v_arr_x = [0.0; MAX_CHANNELS];
        let mut v_arr_y = [0.0; MAX_CHANNELS];
        v_arr_x[0] = vx;
        v_arr_y[0] = vy;

        match config.release {
            DragRelease::Stay { bounds_spring } => {
                let target = (
                    clamp_opt(self.pos.0, config.bounds_x),
                    clamp_opt(self.pos.1, config.bounds_y),
                );
                if reduced || (target.0 == self.pos.0 && target.1 == self.pos.1) {
                    self.pos = target;
                    self.vel = (0.0, 0.0);
                    self.settling = false;
                } else {
                    self.release_target = target;
                    self.release_transition_x = Transition::Spring(bounds_spring);
                    self.release_transition_y = Transition::Spring(bounds_spring);
                    self.engine_x = ChannelEngine::settled_at(1, px, now);
                    self.engine_y = ChannelEngine::settled_at(1, py, now);
                    self.engine_x.set_velocity(1, v_arr_x);
                    self.engine_y.set_velocity(1, v_arr_y);
                    self.engine_x.active = true;
                    self.engine_y.active = true;
                    self.settling = true;
                }
            }
            DragRelease::SpringTo { target, spring } => {
                if reduced {
                    self.pos = target;
                    self.vel = (0.0, 0.0);
                    self.settling = false;
                } else {
                    self.release_target = target;
                    self.release_transition_x = Transition::Spring(spring);
                    self.release_transition_y = Transition::Spring(spring);
                    self.engine_x = ChannelEngine::settled_at(1, px, now);
                    self.engine_y = ChannelEngine::settled_at(1, py, now);
                    self.engine_x.set_velocity(1, v_arr_x);
                    self.engine_y.set_velocity(1, v_arr_y);
                    self.engine_x.active = true;
                    self.engine_y.active = true;
                    self.settling = true;
                }
            }
            DragRelease::Inertia(base) => {
                if reduced {
                    self.pos = (
                        clamp_opt(self.pos.0, config.bounds_x),
                        clamp_opt(self.pos.1, config.bounds_y),
                    );
                    self.vel = (0.0, 0.0);
                    self.settling = false;
                } else {
                    let mut ix = base;
                    let mut iy = base;
                    if ix.bounds.is_none() {
                        ix.bounds = config.bounds_x;
                    }
                    if iy.bounds.is_none() {
                        iy.bounds = config.bounds_y;
                    }
                    self.release_transition_x = Transition::Inertia(ix);
                    self.release_transition_y = Transition::Inertia(iy);
                    self.engine_x = ChannelEngine::settled_at(1, px, now);
                    self.engine_y = ChannelEngine::settled_at(1, py, now);
                    self.engine_x.set_velocity(1, v_arr_x);
                    self.engine_y.set_velocity(1, v_arr_y);
                    self.engine_x.start_inertia(1, ix, now);
                    self.engine_y.start_inertia(1, iy, now);
                    self.settling = self.engine_x.active || self.engine_y.active;
                }
            }
            DragRelease::Snap {
                points,
                len,
                spring,
                projection_deceleration,
            } => {
                let proj = Inertia::new().deceleration(projection_deceleration);
                let natural_x = proj.project_target(self.pos.0, vx);
                let natural_y = proj.project_target(self.pos.1, vy);
                let target = if len == 0 {
                    (0.0, 0.0)
                } else {
                    let mut best = points[0];
                    let mut best_d2 = f32::INFINITY;
                    for &pt in &points[..len] {
                        let dx = pt.0 - natural_x;
                        let dy = pt.1 - natural_y;
                        let d2 = dx * dx + dy * dy;
                        if d2 < best_d2 {
                            best_d2 = d2;
                            best = pt;
                        }
                    }
                    best
                };
                if reduced {
                    self.pos = target;
                    self.vel = (0.0, 0.0);
                    self.settling = false;
                } else {
                    self.release_target = target;
                    self.release_transition_x = Transition::Spring(spring);
                    self.release_transition_y = Transition::Spring(spring);
                    self.engine_x = ChannelEngine::settled_at(1, px, now);
                    self.engine_y = ChannelEngine::settled_at(1, py, now);
                    self.engine_x.set_velocity(1, v_arr_x);
                    self.engine_y.set_velocity(1, v_arr_y);
                    self.engine_x.active = true;
                    self.engine_y.active = true;
                    self.settling = true;
                }
            }
        }
    }
}

/// Reads the current [`DragState`] for `key` before rendering a custom draggable widget.
pub fn drag_state<K: Hash>(ui: &mut Ui<'_>, key: K) -> DragState {
    let now = ui.elapsed().as_secs_f64();
    let theme = ui.theme();
    let (reduced, time_scale, max_dt) = resolve_runtime_settings(&theme, None);
    let (state, active) = ui.local_mut(("__cpui_motion_drag", key), DragSlot::default, |slot| {
        slot.step_idle(now, reduced, time_scale, max_dt)
    });
    if active {
        ui.request_repaint();
    }
    state
}

/// Updates drag tracking and release physics for `key` from `response` and `config`.
///
/// Automatically calls [`Ui::grab`] when pressed so touch drags do not scroll ancestors.
pub fn update_drag<K: Hash>(
    ui: &mut Ui<'_>,
    key: K,
    response: &Response,
    config: DragConfig,
) -> DragState {
    if response.pressed() {
        ui.grab(response);
    }
    let now = ui.elapsed().as_secs_f64();
    let theme = ui.theme();
    let (reduced, _, _) = resolve_runtime_settings(&theme, config.reduced_motion);
    let sample = PointerSample {
        pressed: response.pressed(),
        pointer: ui.pointer(),
        down: ui.input().down && !ui.input().released,
        cancelled: ui.input().cancel,
    };

    let (state, active) = ui.local_mut(("__cpui_motion_drag", key), DragSlot::default, |slot| {
        slot.handle_pointer(sample, &config, now, reduced)
    });

    if config.grab_cursor {
        if state.dragging {
            ui.set_cursor(CursorIcon::Grabbing);
        } else if response.hovered() {
            ui.set_cursor(CursorIcon::Grab);
        }
    }
    if active {
        ui.request_repaint();
    }
    state
}

/// Fluent draggable container builder created by
/// [`MotionUiExt::draggable`](crate::MotionUiExt::draggable).
#[must_use = "a draggable container is placed by `children`"]
pub struct DraggableBuilder<'u, 'a, K: Hash> {
    ui: &'u mut Ui<'a>,
    key: K,
    style: Style,
    config: DragConfig,
}

impl<'u, 'a, K: Hash> DraggableBuilder<'u, 'a, K> {
    pub(crate) fn new(ui: &'u mut Ui<'a>, key: K, config: DragConfig) -> Self {
        Self {
            ui,
            key,
            style: Style::column(),
            config,
        }
    }

    /// Replaces the container's base [`Style`].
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

    /// Sets uniform padding.
    pub fn p(mut self, padding: impl Length) -> Self {
        self.style = self.style.p(padding);
        self
    }

    /// Sets gap between children.
    pub fn gap(mut self, gap: impl Length) -> Self {
        self.style = self.style.gap(gap);
        self
    }

    /// Centers children along both axes.
    pub fn center(mut self) -> Self {
        self.style = self.style.center();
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

    /// Sets shadow.
    pub fn shadow(mut self, blur: impl Length, offset: impl Length, color: Color) -> Self {
        self.style = self.style.shadow(blur, offset, color);
        self
    }

    /// Places the draggable container and returns `(child_result, DragState, Response)`.
    pub fn children<R>(self, f: impl FnOnce(&mut Ui<'a>) -> R) -> (R, DragState, Response) {
        let pre = drag_state(self.ui, &self.key);
        let style = Style {
            offset: (self.style.offset.0 + pre.x, self.style.offset.1 + pre.y),
            ..self.style
        };
        let (result, resp) = self.ui.container(style).children_with_response(f);
        let post = update_drag(self.ui, &self.key, &resp, self.config);
        (result, post, resp)
    }
}
