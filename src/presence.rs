//! Enter and exit lifecycle animations (`Presence` and keyed `PresenceGroup`).
//!
//! In immediate-mode UI, hiding an element with `if show { ... }` unmounts it on the
//! spot and skips any exit animation. [`presence`] and [`presence_group`] keep exiting
//! elements mounted until their exit transition settles, and revive them seamlessly with
//! velocity preserved if they re-enter mid-exit.

use std::hash::Hash;

use cpui::{Style, Ui};

use crate::animatable::{Animatable, MAX_CHANNELS, MotionTransform};
use crate::engine::{ChannelEngine, StepParams, resolve_runtime_settings};
use crate::spec::MotionSpec;
use crate::spring::Spring;
use crate::transition::{Playback, ReducedMotion, Transition};

/// Lifecycle phase of an element inside [`presence`] or [`presence_group`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PresencePhase {
    /// Mounted and animating from `enter_from` toward `present_value`.
    Entering,
    /// Mounted and settled at `present_value`.
    Present,
    /// Logically removed, kept mounted while animating toward `exit_to`.
    Exiting,
}

/// Animated state passed to the render closure of [`presence`] and [`presence_group`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PresenceState<T: Animatable> {
    /// Current lifecycle phase.
    pub phase: PresencePhase,
    /// Current animated value.
    pub value: T,
    /// Per-channel velocity in units per second.
    pub velocity: [f32; MAX_CHANNELS],
    /// `true` when the active transition has settled.
    pub settled: bool,
}

impl<T: Animatable> PresenceState<T> {
    /// Returns `true` while entering.
    #[must_use]
    pub const fn is_entering(&self) -> bool {
        matches!(self.phase, PresencePhase::Entering)
    }

    /// Returns `true` once fully present and settled.
    #[must_use]
    pub const fn is_present(&self) -> bool {
        matches!(self.phase, PresencePhase::Present)
    }

    /// Returns `true` while playing its exit animation (use `.disabled(p.is_exiting())`).
    #[must_use]
    pub const fn is_exiting(&self) -> bool {
        matches!(self.phase, PresencePhase::Exiting)
    }

    /// Returns `true` when the element should accept user interaction (`!is_exiting()`).
    #[must_use]
    pub const fn is_interactive(&self) -> bool {
        !self.is_exiting()
    }
}

impl PresenceState<MotionTransform> {
    /// Current opacity (`0.0..=1.0`).
    #[must_use]
    pub const fn opacity(&self) -> f32 {
        self.value.opacity
    }

    /// Current horizontal offset in logical pixels.
    #[must_use]
    pub const fn offset_x(&self) -> f32 {
        self.value.offset_x
    }

    /// Current vertical offset in logical pixels.
    #[must_use]
    pub const fn offset_y(&self) -> f32 {
        self.value.offset_y
    }

    /// Current uniform/horizontal scale factor.
    #[must_use]
    pub const fn scale_x(&self) -> f32 {
        self.value.scale_x
    }

    /// Current vertical scale factor.
    #[must_use]
    pub const fn scale_y(&self) -> f32 {
        self.value.scale_y
    }

    /// Current clockwise rotation in degrees.
    #[must_use]
    pub const fn rotation(&self) -> f32 {
        self.value.rotation
    }

    /// Applies offset and opacity to a CPUI [`Style`].
    #[must_use]
    pub fn apply_to_style(&self, style: Style) -> Style {
        self.value.apply_to_style(style)
    }
}

/// Configuration for enter and exit animations in [`presence`] and [`presence_group`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PresenceConfig<T: Animatable = MotionTransform> {
    /// Starting value when entering from unmounted.
    pub enter_from: T,
    /// Resting value while present.
    pub present_value: T,
    /// Destination value when exiting before unmounting.
    pub exit_to: T,
    /// Transition used when entering (or reviving mid-exit).
    pub enter_transition: Transition,
    /// Transition used when exiting.
    pub exit_transition: Transition,
    /// Whether an item that is already present on its first frame plays the enter animation.
    pub animate_on_mount: bool,
    /// Optional reduced-motion override.
    pub reduced_motion: Option<ReducedMotion>,
}

impl<T: Animatable> PresenceConfig<T> {
    /// Creates a custom [`PresenceConfig`] sharing `transition` for enter and exit.
    pub fn new(
        enter_from: T,
        present_value: T,
        exit_to: T,
        transition: impl Into<Transition>,
    ) -> Self {
        let transition = transition.into();
        Self {
            enter_from,
            present_value,
            exit_to,
            enter_transition: transition,
            exit_transition: transition,
            animate_on_mount: true,
            reduced_motion: None,
        }
    }

    /// Uses a distinct transition for entering.
    #[must_use]
    pub fn enter_transition(mut self, transition: impl Into<Transition>) -> Self {
        self.enter_transition = transition.into();
        self
    }

    /// Uses a distinct transition for exiting.
    #[must_use]
    pub fn exit_transition(mut self, transition: impl Into<Transition>) -> Self {
        self.exit_transition = transition.into();
        self
    }

    /// Sets whether items already present on frame 0 animate in (`true` by default).
    #[must_use]
    pub const fn animate_on_mount(mut self, animate: bool) -> Self {
        self.animate_on_mount = animate;
        self
    }

    /// Overrides the reduced-motion policy for this presence boundary.
    #[must_use]
    pub const fn reduced_motion(mut self, policy: ReducedMotion) -> Self {
        self.reduced_motion = Some(policy);
        self
    }
}

impl Default for PresenceConfig<MotionTransform> {
    fn default() -> Self {
        Self::fade(Spring::snappy())
    }
}

impl PresenceConfig<MotionTransform> {
    /// Opacity-only fade in and out.
    #[must_use]
    pub fn fade(transition: impl Into<Transition>) -> Self {
        let id = MotionTransform::IDENTITY;
        Self::new(id.with_opacity(0.0), id, id.with_opacity(0.0), transition)
    }

    /// Fades in rising `distance` px from below, exits fading down.
    #[must_use]
    pub fn fade_slide_up(distance: f32, transition: impl Into<Transition>) -> Self {
        let id = MotionTransform::IDENTITY;
        let off = id.with_opacity(0.0).with_offset(0.0, distance);
        Self::new(off, id, off, transition)
    }

    /// Fades in dropping `distance` px from above, exits fading up.
    #[must_use]
    pub fn fade_slide_down(distance: f32, transition: impl Into<Transition>) -> Self {
        let id = MotionTransform::IDENTITY;
        let off = id.with_opacity(0.0).with_offset(0.0, -distance);
        Self::new(off, id, off, transition)
    }

    /// Fades in sliding from the left (`-distance`), exits sliding left.
    #[must_use]
    pub fn fade_slide_left(distance: f32, transition: impl Into<Transition>) -> Self {
        let id = MotionTransform::IDENTITY;
        let off = id.with_opacity(0.0).with_offset(-distance, 0.0);
        Self::new(off, id, off, transition)
    }

    /// Fades in sliding from the right (`+distance`), exits sliding right.
    #[must_use]
    pub fn fade_slide_right(distance: f32, transition: impl Into<Transition>) -> Self {
        let id = MotionTransform::IDENTITY;
        let off = id.with_opacity(0.0).with_offset(distance, 0.0);
        Self::new(off, id, off, transition)
    }

    /// Slides up `distance` px unfaded (sheets, drawers).
    #[must_use]
    pub fn slide_up(distance: f32, transition: impl Into<Transition>) -> Self {
        let id = MotionTransform::IDENTITY;
        let off = id.with_offset(0.0, distance);
        Self::new(off, id, off, transition)
    }

    /// Zooms and fades in from `scale` (for canvas / sized widgets).
    #[must_use]
    pub fn zoom(scale: f32, transition: impl Into<Transition>) -> Self {
        let id = MotionTransform::IDENTITY;
        let off = id.with_opacity(0.0).with_scale(scale);
        Self::new(off, id, off, transition)
    }

    /// Builds a [`PresenceConfig`] using the endpoints of an enter and exit [`MotionSpec`]
    /// (or built-in `Effect` when the `effects` feature is enabled) driven by `transition`.
    #[must_use]
    pub fn from_specs(
        enter: impl Into<MotionSpec>,
        exit: impl Into<MotionSpec>,
        transition: impl Into<Transition>,
    ) -> Self {
        let enter_spec = enter.into();
        let exit_spec = exit.into();
        Self::new(
            enter_spec.start_transform(),
            MotionTransform::IDENTITY,
            exit_spec.end_transform(),
            transition,
        )
    }
}

/// Conversion into a [`PresenceConfig`] for [`presence`] and [`presence_group`].
///
/// Implemented by [`PresenceConfig<T>`] for any [`Animatable`] `T`, and (when the
/// `effects` feature is enabled) by built-in `Presence` transitions such as
/// `Presence::Dialog` and `Presence::ToastBottom`.
pub trait IntoPresenceConfig {
    /// Animated value type delivered in [`PresenceState<Self::Value>`].
    type Value: Animatable;

    /// Converts `self` into a concrete [`PresenceConfig`].
    fn into_presence_config(self) -> PresenceConfig<Self::Value>;
}

impl<T: Animatable> IntoPresenceConfig for PresenceConfig<T> {
    type Value = T;

    fn into_presence_config(self) -> PresenceConfig<T> {
        self
    }
}

#[derive(Debug, Clone, Copy)]
struct PresenceSlot {
    mounted: bool,
    initialized: bool,
    phase: PresencePhase,
    engine: ChannelEngine,
}

impl Default for PresenceSlot {
    fn default() -> Self {
        Self {
            mounted: false,
            initialized: false,
            phase: PresencePhase::Present,
            engine: ChannelEngine::new_uninitialized(),
        }
    }
}

impl PresenceSlot {
    fn step<T: Animatable>(
        &mut self,
        present: bool,
        config: &PresenceConfig<T>,
        now: f64,
        reduced: bool,
        time_scale: f32,
        max_dt: Option<f32>,
    ) -> Option<(PresenceState<T>, bool)> {
        let mut enter_from = [0.0; MAX_CHANNELS];
        let mut present_ch = [0.0; MAX_CHANNELS];
        let mut exit_to = [0.0; MAX_CHANNELS];
        config.enter_from.to_channels(&mut enter_from);
        config.present_value.to_channels(&mut present_ch);
        config.exit_to.to_channels(&mut exit_to);

        if !self.initialized {
            self.initialized = true;
            if !present {
                self.mounted = false;
                return None;
            }
            self.mounted = true;
            if reduced || !config.animate_on_mount {
                self.phase = PresencePhase::Present;
                self.engine = ChannelEngine::settled_at(T::CHANNELS, present_ch, now);
                return Some((
                    PresenceState {
                        phase: PresencePhase::Present,
                        value: config.present_value,
                        velocity: [0.0; MAX_CHANNELS],
                        settled: true,
                    },
                    false,
                ));
            }
            self.phase = PresencePhase::Entering;
            self.engine = ChannelEngine::new_uninitialized();
            let (emitted, vel, active) = self.engine.update(StepParams {
                channels: T::CHANNELS,
                epsilon: T::epsilon(),
                target: present_ch,
                initial: Some(enter_from),
                transition: config.enter_transition,
                playback: Playback::Running,
                reduced: false,
                time_scale,
                max_dt,
                now,
            });
            if !active {
                self.phase = PresencePhase::Present;
            }
            return Some((
                PresenceState {
                    phase: self.phase,
                    value: T::from_channels(&emitted),
                    velocity: vel,
                    settled: !active,
                },
                active,
            ));
        }

        if present {
            if !self.mounted {
                // Newly entering from unmounted.
                self.mounted = true;
                if reduced {
                    self.phase = PresencePhase::Present;
                    self.engine = ChannelEngine::settled_at(T::CHANNELS, present_ch, now);
                    return Some((
                        PresenceState {
                            phase: PresencePhase::Present,
                            value: config.present_value,
                            velocity: [0.0; MAX_CHANNELS],
                            settled: true,
                        },
                        false,
                    ));
                }
                self.phase = PresencePhase::Entering;
                self.engine = ChannelEngine::new_uninitialized();
                let (emitted, vel, active) = self.engine.update(StepParams {
                    channels: T::CHANNELS,
                    epsilon: T::epsilon(),
                    target: present_ch,
                    initial: Some(enter_from),
                    transition: config.enter_transition,
                    playback: Playback::Running,
                    reduced: false,
                    time_scale,
                    max_dt,
                    now,
                });
                if !active {
                    self.phase = PresencePhase::Present;
                }
                return Some((
                    PresenceState {
                        phase: self.phase,
                        value: T::from_channels(&emitted),
                        velocity: vel,
                        settled: !active,
                    },
                    active,
                ));
            }

            // Already mounted (either Entering, Present, or reviving mid-Exiting!).
            if self.phase == PresencePhase::Exiting {
                self.phase = PresencePhase::Entering;
            }
            let (emitted, vel, active) = self.engine.update(StepParams {
                channels: T::CHANNELS,
                epsilon: T::epsilon(),
                target: present_ch,
                initial: None,
                transition: config.enter_transition,
                playback: Playback::Running,
                reduced,
                time_scale,
                max_dt,
                now,
            });
            if !active {
                self.phase = PresencePhase::Present;
            }
            Some((
                PresenceState {
                    phase: self.phase,
                    value: T::from_channels(&emitted),
                    velocity: vel,
                    settled: !active,
                },
                active,
            ))
        } else {
            if !self.mounted {
                return None;
            }
            if reduced {
                self.mounted = false;
                self.engine.active = false;
                return None;
            }
            self.phase = PresencePhase::Exiting;
            let (emitted, vel, active) = self.engine.update(StepParams {
                channels: T::CHANNELS,
                epsilon: T::epsilon(),
                target: exit_to,
                initial: None,
                transition: config.exit_transition,
                playback: Playback::Running,
                reduced: false,
                time_scale,
                max_dt,
                now,
            });
            if !active {
                self.mounted = false;
                return None;
            }
            Some((
                PresenceState {
                    phase: PresencePhase::Exiting,
                    value: T::from_channels(&emitted),
                    velocity: vel,
                    settled: false,
                },
                true,
            ))
        }
    }
}

/// Renders `f` while `present` is `true` **and** keeps rendering it during its exit
/// animation until the exit transition settles.
///
/// If `present` flips back to `true` mid-exit, the element revives smoothly with its
/// current velocity preserved.
pub fn presence<'a, K: Hash, C: IntoPresenceConfig, R>(
    ui: &mut Ui<'a>,
    key: K,
    present: bool,
    config: C,
    f: impl FnOnce(&mut Ui<'a>, PresenceState<C::Value>) -> R,
) -> Option<R> {
    let config = config.into_presence_config();
    let now = ui.elapsed().as_secs_f64();
    let theme = ui.theme();
    let (reduced, time_scale, max_dt) = resolve_runtime_settings(&theme, config.reduced_motion);

    let step_result = ui.local_mut(
        ("__cpui_motion_presence", key),
        PresenceSlot::default,
        |slot| slot.step(present, &config, now, reduced, time_scale, max_dt),
    );

    let (state, active) = step_result?;
    if active {
        ui.request_repaint();
    }
    Some(f(ui, state))
}

struct GroupEntry<K, Item> {
    key: K,
    item: Item,
    slot: PresenceSlot,
    present_this_frame: bool,
}

struct PresenceGroupStore<K, Item> {
    entries: Vec<GroupEntry<K, Item>>,
}

impl<K, Item> Default for PresenceGroupStore<K, Item> {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
        }
    }
}

/// Renders a keyed list of items with automatic enter, exit, and mid-exit revival
/// animations.
///
/// Removed items remain rendered in place with [`PresencePhase::Exiting`] until their exit
/// transition finishes. Steady frames with no additions or removals perform zero heap
/// allocations (updating existing cached items via [`Clone::clone_from`]).
pub fn presence_group<'a, GK, K, Item, C>(
    ui: &mut Ui<'a>,
    group_key: GK,
    items: &[Item],
    mut key_fn: impl FnMut(&Item) -> K,
    config: C,
    mut render: impl FnMut(&mut Ui<'a>, &Item, PresenceState<C::Value>),
) where
    GK: Hash,
    K: Hash + Eq + Clone + 'static,
    Item: Clone + 'static,
    C: IntoPresenceConfig,
{
    let config = config.into_presence_config();
    let now = ui.elapsed().as_secs_f64();
    let theme = ui.theme();
    let (reduced, time_scale, max_dt) = resolve_runtime_settings(&theme, config.reduced_motion);

    // Swap store out temporarily so `render` can freely borrow `ui: &mut Ui<'a>`,
    // then swap back at the end — zero heap allocations on steady frames.
    let mut store = ui.local_mut(
        ("__cpui_motion_presence_group", &group_key),
        PresenceGroupStore::<K, Item>::default,
        std::mem::take,
    );

    for entry in &mut store.entries {
        entry.present_this_frame = false;
    }

    // First mark which cached entries remain live this frame so exiting items
    // stay anchored in place even on the very frame they are removed.
    for item in items {
        let key = key_fn(item);
        if let Some(entry) = store.entries.iter_mut().find(|e| e.key == key) {
            entry.item.clone_from(item);
            entry.present_this_frame = true;
        }
    }

    // Reconcile live items in their exact caller order while leaving absent/exiting
    // entries anchored at their previous visual slots.
    let mut insert_cursor = 0usize;
    for item in items {
        while insert_cursor < store.entries.len()
            && !store.entries[insert_cursor].present_this_frame
        {
            insert_cursor += 1;
        }
        let key = key_fn(item);
        if let Some(pos) = store.entries.iter().position(|e| e.key == key) {
            if pos != insert_cursor {
                let entry = store.entries.remove(pos);
                let target = if pos < insert_cursor {
                    insert_cursor - 1
                } else {
                    insert_cursor
                };
                store.entries.insert(target, entry);
                insert_cursor = target + 1;
            } else {
                insert_cursor += 1;
            }
        } else {
            let at = insert_cursor.min(store.entries.len());
            store.entries.insert(
                at,
                GroupEntry {
                    key,
                    item: item.clone(),
                    slot: PresenceSlot::default(),
                    present_this_frame: true,
                },
            );
            insert_cursor = at + 1;
        }
    }

    let mut any_active = false;
    let mut i = 0;
    while i < store.entries.len() {
        let present = store.entries[i].present_this_frame;
        let stepped =
            store.entries[i].slot.step(present, &config, now, reduced, time_scale, max_dt);
        if let Some((state, active)) = stepped {
            any_active |= active;
            let key = &store.entries[i].key;
            let item = &store.entries[i].item;
            ui.key(key, |ui| {
                render(ui, item, state);
            });
            i += 1;
        } else {
            store.entries.remove(i);
        }
    }

    if any_active {
        ui.request_repaint();
    }

    // Restore store into `local_mut`, retaining Vec capacity for future frames.
    ui.local_mut(
        ("__cpui_motion_presence_group", &group_key),
        PresenceGroupStore::<K, Item>::default,
        |slot| {
            *slot = store;
        },
    );
}
