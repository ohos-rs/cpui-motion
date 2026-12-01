//! Ergonomic [`MotionUiExt`] extension trait on [`cpui::Ui`] and stack-allocated builders.

use std::hash::Hash;
use std::time::Duration;

use cpui::{Rect, Style, Ui};

use crate::animatable::{Animatable, MAX_CHANNELS, MotionTransform, Phase};
use crate::container::MotionContainer;
use crate::engine::{
    ChannelEngine, KeyframeEngine, MotionOutput, StepParams, resolve_runtime_settings,
};
use crate::gesture::{DragConfig, DragState, DraggableBuilder, drag_state, update_drag};
use crate::keyframes::{KeyframeTiming, Keyframes};
use crate::layout::{FlipBuilder, RevealBuilder, flip_rect, follow_rect};
use crate::presence::{IntoPresenceConfig, PresenceState, presence, presence_group};
use crate::spec::MotionSpec;
use crate::spring::Spring;
use crate::transition::{MotionConfig, MotionConfigGuard, Playback, ReducedMotion, Transition};
use crate::tween::Tween;
use crate::variants::{Orchestration, VariantScope};

/// Stack-allocated builder for [`MotionUiExt::motion_with`].
#[must_use = "call `.get()` or `.output()` to evaluate the animated value"]
pub struct MotionBuilder<'u, 'a, K: Hash, T: Animatable> {
    ui: &'u mut Ui<'a>,
    key: K,
    target: T,
    initial: Option<T>,
    transition: Transition,
    playback: Playback,
    reduced: Option<ReducedMotion>,
}

impl<'u, 'a, K: Hash, T: Animatable> MotionBuilder<'u, 'a, K, T> {
    /// Sets the starting value used on initial mount (so the value animates in on frame 0).
    pub fn initial(mut self, initial: T) -> Self {
        self.initial = Some(initial);
        self
    }

    /// Sets the [`Playback`] state (`Running`, `Paused`, `Stopped`, `Completed`, `Cancelled`).
    pub fn playback(mut self, playback: Playback) -> Self {
        self.playback = playback;
        self
    }

    /// Delays starting the transition by `delay`.
    pub fn delay(mut self, delay: Duration) -> Self {
        self.transition = self.transition.delay(delay);
        self
    }

    /// Caps output redraw updates to at most `hz` frames per second.
    pub fn max_fps(mut self, hz: f32) -> Self {
        self.transition = self.transition.max_fps(hz);
        self
    }

    /// Overrides the reduced-motion policy for this animation.
    pub fn reduced_motion(mut self, policy: ReducedMotion) -> Self {
        self.reduced = Some(policy);
        self
    }

    /// Evaluates the animation and returns the current value `T`.
    pub fn get(self) -> T {
        self.output().value
    }

    /// Evaluates the animation and returns the full [`MotionOutput<T>`] (value, velocity, settled).
    pub fn output(self) -> MotionOutput<T> {
        let now = self.ui.elapsed().as_secs_f64();
        let theme = self.ui.theme();
        let (reduced, time_scale, max_dt) = resolve_runtime_settings(&theme, self.reduced);

        let mut target_ch = [0.0; MAX_CHANNELS];
        self.target.to_channels(&mut target_ch);
        let initial_ch = self.initial.map(|v| {
            let mut ch = [0.0; MAX_CHANNELS];
            v.to_channels(&mut ch);
            ch
        });

        let (emitted, vel, active) = self.ui.local_mut(
            ("__cpui_motion_value", self.key),
            ChannelEngine::new_uninitialized,
            |engine| {
                engine.update(StepParams {
                    channels: T::CHANNELS,
                    epsilon: T::epsilon(),
                    target: target_ch,
                    initial: initial_ch,
                    transition: self.transition,
                    playback: self.playback,
                    reduced,
                    time_scale,
                    max_dt,
                    now,
                })
            },
        );

        if active {
            self.ui.request_repaint();
        }

        MotionOutput {
            value: T::from_channels(&emitted),
            velocity: vel,
            settled: !active,
            active,
        }
    }
}

/// Stack-allocated builder for [`MotionUiExt::keyframes_with`].
#[must_use = "call `.get()` or `.output()` to evaluate the keyframe track"]
pub struct KeyframesBuilder<'u, 'a, K: Hash, T: Animatable> {
    ui: &'u mut Ui<'a>,
    key: K,
    keyframes: Keyframes<T>,
    timing: KeyframeTiming,
    trigger: u64,
    playback: Playback,
    reduced: Option<ReducedMotion>,
}

impl<'u, 'a, K: Hash, T: Animatable> KeyframesBuilder<'u, 'a, K, T> {
    /// Restarts the keyframe animation whenever `trigger` changes (ideal for error shakes
    /// or click bursts driven by a counter).
    pub fn trigger(mut self, trigger: u64) -> Self {
        self.trigger = trigger;
        self
    }

    /// Sets the [`Playback`] state.
    pub fn playback(mut self, playback: Playback) -> Self {
        self.playback = playback;
        self
    }

    /// Overrides the reduced-motion policy.
    pub fn reduced_motion(mut self, policy: ReducedMotion) -> Self {
        self.reduced = Some(policy);
        self
    }

    /// Evaluates the keyframe track and returns the current value `T`.
    pub fn get(self) -> T {
        self.output().value
    }

    /// Evaluates the keyframe track and returns the full [`MotionOutput<T>`].
    pub fn output(self) -> MotionOutput<T> {
        let now = self.ui.elapsed().as_secs_f64();
        let theme = self.ui.theme();
        let (reduced, time_scale, max_dt) = resolve_runtime_settings(&theme, self.reduced);
        let resolved = self.keyframes.resolve();

        let (emitted, vel, active) = self.ui.local_mut(
            ("__cpui_motion_keyframes", self.key),
            KeyframeEngine::default,
            |engine| {
                engine.update(
                    &resolved,
                    &self.timing,
                    self.trigger,
                    self.playback,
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

        MotionOutput {
            value: T::from_channels(&emitted),
            velocity: vel,
            settled: !active,
            active,
        }
    }
}

/// Extension trait adding state-driven animations, keyframes, presets, presence,
/// FLIP layout transitions, reveals, gestures, and animated containers to [`cpui::Ui`].
pub trait MotionUiExt<'a> {
    /// Animates any [`Animatable`] value toward `target` using `transition`
    /// (`Spring`, `Tween`, `Inertia`, or `Transition`).
    ///
    /// State is keyed under the current CPUI parent scope via `ui.local_mut`,
    /// automatically garbage-collected when unmounted, and preserves velocity
    /// when `target` changes mid-flight.
    fn motion<K: Hash, T: Animatable>(
        &mut self,
        key: K,
        target: T,
        transition: impl Into<Transition>,
    ) -> T;

    /// Returns a [`MotionBuilder`] for configuring initial value, playback, delay,
    /// `max_fps`, reduced-motion overrides, or inspecting velocity via `.output()`.
    fn motion_with<K: Hash, T: Animatable>(
        &mut self,
        key: K,
        target: T,
        transition: impl Into<Transition>,
    ) -> MotionBuilder<'_, 'a, K, T>;

    /// Shorthand for state-driven spring motion toward `target`.
    fn spring<K: Hash, T: Animatable>(&mut self, key: K, target: T, spring: Spring) -> T;

    /// Springs a `bool` or [`Phase`] target and returns an unbounded [`Phase`]
    /// (preserving overshoot for derived [`Phase::interpolate`] calls).
    fn spring_phase<K: Hash>(&mut self, key: K, target: impl Into<Phase>, spring: Spring) -> Phase;

    /// Shorthand for state-driven tween motion toward `target`.
    fn tween<K: Hash, T: Animatable>(&mut self, key: K, target: T, tween: Tween) -> T;

    /// Plays a stack-backed [`Keyframes<T>`] track with `timing`.
    fn keyframes<K: Hash, T: Animatable>(
        &mut self,
        key: K,
        keyframes: Keyframes<T>,
        timing: KeyframeTiming,
    ) -> T;

    /// Returns a [`KeyframesBuilder`] supporting `.trigger(...)`, `.playback(...)`,
    /// reduced-motion overrides, and `.output()`.
    fn keyframes_with<K: Hash, T: Animatable>(
        &mut self,
        key: K,
        keyframes: Keyframes<T>,
        timing: KeyframeTiming,
    ) -> KeyframesBuilder<'_, 'a, K, T>;

    /// Plays a [`MotionSpec`] (or built-in `Effect` when the `effects` feature is enabled)
    /// on mount or continuously for looping specs.
    fn play<K: Hash>(&mut self, key: K, spec: impl Into<MotionSpec>) -> MotionTransform;

    /// Plays a one-shot [`MotionSpec`] (or built-in `Effect` when the `effects` feature is
    /// enabled) whenever `trigger` changes (at rest when `trigger == 0`).
    ///
    /// Ideal for attention animations like shake on validation errors.
    fn play_on<K: Hash>(
        &mut self,
        key: K,
        trigger: u64,
        spec: impl Into<MotionSpec>,
    ) -> MotionTransform;

    /// Runs `f` with `config` as the active ambient [`MotionConfig`] for the subtree.
    fn motion_config<R>(&mut self, config: MotionConfig, f: impl FnOnce(&mut Ui<'a>) -> R) -> R;

    /// Runs `f` with an orchestrated [`VariantScope<V>`] propagating variant state and
    /// allocation-free child stagger delays.
    fn variants<V: Copy, R>(
        &mut self,
        variant: V,
        orchestration: Orchestration,
        f: impl FnOnce(&mut Ui<'a>, &mut VariantScope<V>) -> R,
    ) -> R;

    /// Keeps an element mounted through its exit animation when `present` becomes `false`,
    /// reviving smoothly with velocity preserved if `present` flips back to `true` mid-exit.
    ///
    /// Accepts either a [`PresenceConfig`](crate::PresenceConfig) or (with the `effects`
    /// feature) a built-in `Presence` transition such as `Presence::Dialog`.
    fn presence<K: Hash, C: IntoPresenceConfig, R>(
        &mut self,
        key: K,
        present: bool,
        config: C,
        f: impl FnOnce(&mut Ui<'a>, PresenceState<C::Value>) -> R,
    ) -> Option<R>;

    /// Renders a keyed list with automatic enter, exit, and mid-exit revival animations.
    ///
    /// Accepts either a [`PresenceConfig`](crate::PresenceConfig) or (with the `effects`
    /// feature) a built-in `Presence` transition such as `Presence::ListItem`.
    fn presence_group<GK, K, Item, C>(
        &mut self,
        group_key: GK,
        items: &[Item],
        key_fn: impl FnMut(&Item) -> K,
        config: C,
        render: impl FnMut(&mut Ui<'a>, &Item, PresenceState<C::Value>),
    ) where
        GK: Hash,
        K: Hash + Eq + Clone + 'static,
        Item: Clone + 'static,
        C: IntoPresenceConfig;

    /// Creates a spring- or tween-driven collapsible reveal wrapper.
    fn reveal<K: Hash>(
        &mut self,
        key: K,
        open: bool,
        transition: impl Into<Transition>,
    ) -> RevealBuilder<'_, 'a, K>;

    /// Creates a FLIP-animated container that glides smoothly whenever its layout origin moves.
    fn flip<K: Hash>(
        &mut self,
        key: K,
        transition: impl Into<Transition>,
    ) -> FlipBuilder<'_, 'a, K>;

    /// Low-level FLIP offset calculation for a measured un-offset layout `rect`.
    fn flip_rect<K: Hash>(
        &mut self,
        key: K,
        rect: Rect,
        transition: impl Into<Transition>,
    ) -> (f32, f32);

    /// Smoothly follows an active target [`Rect`] (shared-element indicator / `layoutId`).
    fn follow_rect<K: Hash>(
        &mut self,
        key: K,
        target: Option<Rect>,
        transition: impl Into<Transition>,
    ) -> Option<Rect>;

    /// Creates a pointer-following draggable container with release physics (inertia, spring, or snap).
    fn draggable<K: Hash>(&mut self, key: K, config: DragConfig) -> DraggableBuilder<'_, 'a, K>;

    /// Reads the live [`DragState`] for a custom draggable widget before rendering it.
    fn drag_state<K: Hash>(&mut self, key: K) -> DragState;

    /// Updates drag tracking and release physics for a custom draggable widget from its [`cpui::Response`].
    fn update_drag<K: Hash>(
        &mut self,
        key: K,
        response: &cpui::Response,
        config: DragConfig,
    ) -> DragState;

    /// Creates an animated container with a custom [`Style`].
    fn motion_container<K: Hash>(&mut self, key: K, style: Style) -> MotionContainer<'_, 'a, K>;

    /// Creates an animated row container.
    fn motion_row<K: Hash>(&mut self, key: K) -> MotionContainer<'_, 'a, K>;

    /// Creates an animated column container.
    fn motion_column<K: Hash>(&mut self, key: K) -> MotionContainer<'_, 'a, K>;

    /// Creates an animated stack container.
    fn motion_stack<K: Hash>(&mut self, key: K) -> MotionContainer<'_, 'a, K>;

    /// Creates an animated card container styled from the current CPUI theme.
    fn motion_card<K: Hash>(&mut self, key: K) -> MotionContainer<'_, 'a, K>;

    /// Synchronized `0.0..=1.0` skeleton shimmer sweep position (`effects` feature).
    #[cfg(feature = "effects")]
    fn shimmer<K: Hash>(&mut self, key: K) -> f32;

    /// Synchronized skeleton placeholder opacity pulse in `0.35..=0.85` (`effects` feature).
    #[cfg(feature = "effects")]
    fn skeleton_pulse<K: Hash>(&mut self, key: K) -> f32;

    /// Staggered bouncing chat typing indicator Y offsets (`effects` feature).
    #[cfg(feature = "effects")]
    fn typing_dots<K: Hash>(
        &mut self,
        key: K,
        count: usize,
    ) -> [f32; crate::effects::MAX_TYPING_DOTS];

    /// Synchronized clockwise spinner rotation angle in degrees (`effects` feature).
    #[cfg(feature = "effects")]
    fn spinner_angle<K: Hash>(&mut self, key: K, period_ms: f32) -> f32;

    /// Expanding notification / radar ping ring `(scale, opacity)` (`effects` feature).
    #[cfg(feature = "effects")]
    fn pulse_ring<K: Hash>(&mut self, key: K) -> (f32, f32);

    /// Material-style indeterminate linear progress bar `(start_frac, end_frac)` (`effects` feature).
    #[cfg(feature = "effects")]
    fn indeterminate_bar<K: Hash>(&mut self, key: K) -> (f32, f32);

    /// Smooth exponential ease-out numeric counter toward `target` (`effects` feature).
    #[cfg(feature = "effects")]
    fn count_up<K: Hash>(&mut self, key: K, target: f32) -> f32;

    /// Smooth typewriter character reveal count in `0..=total_chars` (`effects` feature).
    #[cfg(feature = "effects")]
    fn typewriter<K: Hash>(&mut self, key: K, total_chars: usize, chars_per_sec: f32) -> usize;

    /// Perceptually uniform Oklab hue cycle color (`effects` feature).
    #[cfg(feature = "effects")]
    fn rainbow_oklab<K: Hash>(
        &mut self,
        key: K,
        period_ms: f32,
        lightness: f32,
        chroma: f32,
    ) -> cpui::Color;

    /// Continuous horizontal marquee scroll offset in `0.0..span` (`effects` feature).
    #[cfg(feature = "effects")]
    fn marquee<K: Hash>(&mut self, key: K, span: f32, speed_px_per_sec: f32) -> f32;
}

impl<'a> MotionUiExt<'a> for Ui<'a> {
    fn motion<K: Hash, T: Animatable>(
        &mut self,
        key: K,
        target: T,
        transition: impl Into<Transition>,
    ) -> T {
        self.motion_with(key, target, transition).get()
    }

    fn motion_with<K: Hash, T: Animatable>(
        &mut self,
        key: K,
        target: T,
        transition: impl Into<Transition>,
    ) -> MotionBuilder<'_, 'a, K, T> {
        MotionBuilder {
            ui: self,
            key,
            target,
            initial: None,
            transition: transition.into(),
            playback: Playback::Running,
            reduced: None,
        }
    }

    fn spring<K: Hash, T: Animatable>(&mut self, key: K, target: T, spring: Spring) -> T {
        self.motion(key, target, Transition::Spring(spring))
    }

    fn spring_phase<K: Hash>(&mut self, key: K, target: impl Into<Phase>, spring: Spring) -> Phase {
        self.motion(key, target.into(), Transition::Spring(spring))
    }

    fn tween<K: Hash, T: Animatable>(&mut self, key: K, target: T, tween: Tween) -> T {
        self.motion(key, target, Transition::Tween(tween))
    }

    fn keyframes<K: Hash, T: Animatable>(
        &mut self,
        key: K,
        keyframes: Keyframes<T>,
        timing: KeyframeTiming,
    ) -> T {
        self.keyframes_with(key, keyframes, timing).get()
    }

    fn keyframes_with<K: Hash, T: Animatable>(
        &mut self,
        key: K,
        keyframes: Keyframes<T>,
        timing: KeyframeTiming,
    ) -> KeyframesBuilder<'_, 'a, K, T> {
        KeyframesBuilder {
            ui: self,
            key,
            keyframes,
            timing,
            trigger: 0,
            playback: Playback::Running,
            reduced: None,
        }
    }

    fn play<K: Hash>(&mut self, key: K, spec: impl Into<MotionSpec>) -> MotionTransform {
        let spec = spec.into();
        if let Some(spring) = spec.spring {
            let start = spec.start_transform();
            let end = spec.end_transform();
            return self
                .motion_with(key, end, spring.delay(spec.timing.delay))
                .initial(start)
                .get();
        }
        self.keyframes(key, spec.keyframes, spec.timing)
    }

    fn play_on<K: Hash>(
        &mut self,
        key: K,
        trigger: u64,
        spec: impl Into<MotionSpec>,
    ) -> MotionTransform {
        let spec = spec.into();
        if trigger == 0 {
            // Keep resting at identity until triggered at least once (and keep slot warm).
            let rest = Keyframes::from_values([MotionTransform::IDENTITY]);
            return self.keyframes_with(key, rest, KeyframeTiming::ms(0.0)).trigger(0).get();
        }
        if let Some(spring) = spec.spring {
            let start = spec.start_transform();
            let end = spec.end_transform();
            return self
                .motion_with((key, trigger), end, spring.delay(spec.timing.delay))
                .initial(start)
                .get();
        }
        self.keyframes_with(key, spec.keyframes, spec.timing).trigger(trigger).get()
    }

    fn motion_config<R>(&mut self, config: MotionConfig, f: impl FnOnce(&mut Ui<'a>) -> R) -> R {
        let _guard = MotionConfigGuard::push(config);
        f(self)
    }

    fn variants<V: Copy, R>(
        &mut self,
        variant: V,
        orchestration: Orchestration,
        f: impl FnOnce(&mut Ui<'a>, &mut VariantScope<V>) -> R,
    ) -> R {
        let mut scope = VariantScope::new(variant, orchestration);
        f(self, &mut scope)
    }

    fn presence<K: Hash, C: IntoPresenceConfig, R>(
        &mut self,
        key: K,
        present: bool,
        config: C,
        f: impl FnOnce(&mut Ui<'a>, PresenceState<C::Value>) -> R,
    ) -> Option<R> {
        presence(self, key, present, config, f)
    }

    fn presence_group<GK, K, Item, C>(
        &mut self,
        group_key: GK,
        items: &[Item],
        key_fn: impl FnMut(&Item) -> K,
        config: C,
        render: impl FnMut(&mut Ui<'a>, &Item, PresenceState<C::Value>),
    ) where
        GK: Hash,
        K: Hash + Eq + Clone + 'static,
        Item: Clone + 'static,
        C: IntoPresenceConfig,
    {
        presence_group(self, group_key, items, key_fn, config, render);
    }

    fn reveal<K: Hash>(
        &mut self,
        key: K,
        open: bool,
        transition: impl Into<Transition>,
    ) -> RevealBuilder<'_, 'a, K> {
        RevealBuilder::new(self, key, open, transition.into())
    }

    fn flip<K: Hash>(
        &mut self,
        key: K,
        transition: impl Into<Transition>,
    ) -> FlipBuilder<'_, 'a, K> {
        FlipBuilder::new(self, key, transition.into())
    }

    fn flip_rect<K: Hash>(
        &mut self,
        key: K,
        rect: Rect,
        transition: impl Into<Transition>,
    ) -> (f32, f32) {
        flip_rect(self, key, rect, transition)
    }

    fn follow_rect<K: Hash>(
        &mut self,
        key: K,
        target: Option<Rect>,
        transition: impl Into<Transition>,
    ) -> Option<Rect> {
        follow_rect(self, key, target, transition)
    }

    fn draggable<K: Hash>(&mut self, key: K, config: DragConfig) -> DraggableBuilder<'_, 'a, K> {
        DraggableBuilder::new(self, key, config)
    }

    fn drag_state<K: Hash>(&mut self, key: K) -> DragState {
        drag_state(self, key)
    }

    fn update_drag<K: Hash>(
        &mut self,
        key: K,
        response: &cpui::Response,
        config: DragConfig,
    ) -> DragState {
        update_drag(self, key, response, config)
    }

    fn motion_container<K: Hash>(&mut self, key: K, style: Style) -> MotionContainer<'_, 'a, K> {
        MotionContainer::new(self, key, style)
    }

    fn motion_row<K: Hash>(&mut self, key: K) -> MotionContainer<'_, 'a, K> {
        MotionContainer::new(self, key, Style::row())
    }

    fn motion_column<K: Hash>(&mut self, key: K) -> MotionContainer<'_, 'a, K> {
        MotionContainer::new(self, key, Style::column())
    }

    fn motion_stack<K: Hash>(&mut self, key: K) -> MotionContainer<'_, 'a, K> {
        MotionContainer::new(self, key, Style::stack())
    }

    fn motion_card<K: Hash>(&mut self, key: K) -> MotionContainer<'_, 'a, K> {
        let t = self.theme();
        let style = Style::column()
            .w_fill()
            .p(t.spacing * 2.0)
            .gap(t.spacing * 1.5)
            .bg(t.surface)
            .border(1, t.border)
            .rounded(t.radius_lg)
            .shadow(12, 2, t.shadow);
        MotionContainer::new(self, key, style)
    }

    #[cfg(feature = "effects")]
    fn shimmer<K: Hash>(&mut self, key: K) -> f32 {
        crate::effects::shimmer(self, key)
    }

    #[cfg(feature = "effects")]
    fn skeleton_pulse<K: Hash>(&mut self, key: K) -> f32 {
        crate::effects::skeleton_pulse(self, key)
    }

    #[cfg(feature = "effects")]
    fn typing_dots<K: Hash>(
        &mut self,
        key: K,
        count: usize,
    ) -> [f32; crate::effects::MAX_TYPING_DOTS] {
        crate::effects::typing_dots(self, key, count)
    }

    #[cfg(feature = "effects")]
    fn spinner_angle<K: Hash>(&mut self, key: K, period_ms: f32) -> f32 {
        crate::effects::spinner_angle(self, key, period_ms)
    }

    #[cfg(feature = "effects")]
    fn pulse_ring<K: Hash>(&mut self, key: K) -> (f32, f32) {
        crate::effects::pulse_ring(self, key)
    }

    #[cfg(feature = "effects")]
    fn indeterminate_bar<K: Hash>(&mut self, key: K) -> (f32, f32) {
        crate::effects::indeterminate_bar(self, key)
    }

    #[cfg(feature = "effects")]
    fn count_up<K: Hash>(&mut self, key: K, target: f32) -> f32 {
        crate::effects::count_up(self, key, target)
    }

    #[cfg(feature = "effects")]
    fn typewriter<K: Hash>(&mut self, key: K, total_chars: usize, chars_per_sec: f32) -> usize {
        crate::effects::typewriter(self, key, total_chars, chars_per_sec)
    }

    #[cfg(feature = "effects")]
    fn rainbow_oklab<K: Hash>(
        &mut self,
        key: K,
        period_ms: f32,
        lightness: f32,
        chroma: f32,
    ) -> cpui::Color {
        crate::effects::rainbow_oklab(self, key, period_ms, lightness, chroma)
    }

    #[cfg(feature = "effects")]
    fn marquee<K: Hash>(&mut self, key: K, span: f32, speed_px_per_sec: f32) -> f32 {
        crate::effects::marquee(self, key, span, speed_px_per_sec)
    }
}
