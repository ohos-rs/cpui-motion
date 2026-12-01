//! Stack-backed multi-stop keyframe animations with WAAPI offset resolution,
//! per-segment easing, backwards fill during delay, repeat, direction, and phase sync.

use std::time::Duration;

use crate::animatable::{Animatable, MAX_CHANNELS};
use crate::easing::Easing;
use crate::tween::{PlaybackDirection, Repeat};

/// Maximum number of stops stored inline inside [`Keyframes`].
///
/// Storing keyframes inline eliminates per-frame heap allocations.
pub const MAX_KEYFRAMES: usize = 8;

/// A single keyframe stop in a [`Keyframes`] track.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Keyframe<T> {
    /// Position in `0.0..=1.0`, or `None` to spread evenly between neighboring offsets.
    pub offset: Option<f32>,
    /// Value at this stop.
    pub value: T,
    /// Easing for the segment starting at this stop (`None` uses [`KeyframeTiming::easing`]).
    pub easing: Option<Easing>,
}

impl<T> Keyframe<T> {
    /// Creates an auto-spaced keyframe holding `value`.
    pub const fn new(value: T) -> Self {
        Self {
            offset: None,
            value,
            easing: None,
        }
    }

    /// Creates a keyframe at explicit normalized `offset` (`0.0..=1.0`).
    pub const fn at(offset: f32, value: T) -> Self {
        Self {
            offset: Some(offset),
            value,
            easing: None,
        }
    }

    /// Sets the easing curve for the segment starting at this keyframe.
    #[must_use]
    pub const fn ease(mut self, easing: Easing) -> Self {
        self.easing = Some(easing);
        self
    }
}

/// Playback timing for a [`Keyframes`] animation (mirrors CSS `@keyframes` timing).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KeyframeTiming {
    /// Duration of one iteration.
    pub duration: Duration,
    /// Delay before the first iteration (first keyframe holds during delay: `fill-mode: backwards`).
    pub delay: Duration,
    /// Default easing for segments without their own [`Keyframe::easing`].
    pub easing: Easing,
    /// Iteration count.
    pub repeat: Repeat,
    /// Playback direction across iterations.
    pub direction: PlaybackDirection,
    /// When `true`, derives phase from the shared `ui.elapsed()` clock so multiple
    /// repeating elements stay visually synchronized (like GPUI's `repeat_synced`).
    pub synced: bool,
    /// Optional output frame-rate cap in Hz to reduce CPU redraws.
    pub max_fps: Option<f32>,
}

impl Default for KeyframeTiming {
    fn default() -> Self {
        Self::ms(300.0)
    }
}

impl KeyframeTiming {
    /// Creates a single-iteration timing of `duration` with CSS `ease`.
    pub const fn new(duration: Duration) -> Self {
        Self {
            duration,
            delay: Duration::ZERO,
            easing: Easing::Ease,
            repeat: Repeat::Once,
            direction: PlaybackDirection::Normal,
            synced: false,
            max_fps: None,
        }
    }

    /// Creates a timing lasting `ms` milliseconds per iteration.
    #[must_use]
    pub fn ms(ms: f32) -> Self {
        let secs = if ms.is_finite() && ms > 0.0 {
            f64::from(ms) / 1000.0
        } else {
            0.0
        };
        Self::new(Duration::from_secs_f64(secs))
    }

    /// Creates a timing lasting `secs` seconds per iteration.
    #[must_use]
    pub fn secs(secs: f32) -> Self {
        let secs = if secs.is_finite() && secs > 0.0 {
            f64::from(secs)
        } else {
            0.0
        };
        Self::new(Duration::from_secs_f64(secs))
    }

    /// Overrides the iteration duration.
    #[must_use]
    pub const fn duration(mut self, duration: Duration) -> Self {
        self.duration = duration;
        self
    }

    /// Overrides the iteration duration in milliseconds.
    #[must_use]
    pub fn duration_ms(self, ms: f32) -> Self {
        let secs = if ms.is_finite() && ms > 0.0 {
            f64::from(ms) / 1000.0
        } else {
            0.0
        };
        self.duration(Duration::from_secs_f64(secs))
    }

    /// Sets the default per-segment easing curve.
    #[must_use]
    pub const fn ease(mut self, easing: Easing) -> Self {
        self.easing = easing;
        self
    }

    /// Sets the initial delay before iteration 0 starts.
    #[must_use]
    pub const fn delay(mut self, delay: Duration) -> Self {
        self.delay = delay;
        self
    }

    /// Sets the initial delay in milliseconds.
    #[must_use]
    pub fn delay_ms(self, ms: f32) -> Self {
        let secs = if ms.is_finite() && ms > 0.0 {
            f64::from(ms) / 1000.0
        } else {
            0.0
        };
        self.delay(Duration::from_secs_f64(secs))
    }

    /// Sets the iteration repeat mode.
    #[must_use]
    pub const fn repeat(mut self, repeat: Repeat) -> Self {
        self.repeat = repeat;
        self
    }

    /// Repeats indefinitely.
    #[must_use]
    pub const fn infinite(mut self) -> Self {
        self.repeat = Repeat::Infinite;
        self
    }

    /// Repeats indefinitely, phase-locked to the shared UI clock (`ui.elapsed()`).
    #[must_use]
    pub const fn repeat_synced(mut self) -> Self {
        self.repeat = Repeat::Infinite;
        self.synced = true;
        self
    }

    /// Sets playback direction across iterations.
    #[must_use]
    pub const fn direction(mut self, direction: PlaybackDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Alternates forward and backward across iterations.
    #[must_use]
    pub const fn yoyo(mut self) -> Self {
        self.direction = PlaybackDirection::Alternate;
        self
    }

    /// Caps output updates to at most `hz` frames per second.
    #[must_use]
    pub const fn max_fps(mut self, hz: f32) -> Self {
        self.max_fps = Some(hz);
        self
    }
}

/// Inline stack-backed sequence of up to [`MAX_KEYFRAMES`] stops for any [`Animatable`] type.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Keyframes<T: Animatable> {
    frames: [Option<Keyframe<T>>; MAX_KEYFRAMES],
    len: usize,
}

impl<T: Animatable> Default for Keyframes<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Animatable> Keyframes<T> {
    /// Creates an empty keyframe track.
    pub const fn new() -> Self {
        Self {
            frames: [None; MAX_KEYFRAMES],
            len: 0,
        }
    }

    /// Builds a keyframe track from evenly spaced values (at most [`MAX_KEYFRAMES`]).
    #[must_use]
    pub fn from_values(values: impl IntoIterator<Item = T>) -> Self {
        let mut kf = Self::new();
        for value in values {
            kf = kf.push(Keyframe::new(value));
        }
        kf
    }

    /// Builds a keyframe track from explicit [`Keyframe`] stops (at most [`MAX_KEYFRAMES`]).
    #[must_use]
    pub fn from_keyframes(frames: impl IntoIterator<Item = Keyframe<T>>) -> Self {
        let mut kf = Self::new();
        for frame in frames {
            kf = kf.push(frame);
        }
        kf
    }

    /// Appends a keyframe stop (stops beyond [`MAX_KEYFRAMES`] are ignored).
    #[must_use]
    pub const fn push(mut self, frame: Keyframe<T>) -> Self {
        if self.len < MAX_KEYFRAMES {
            self.frames[self.len] = Some(frame);
            self.len += 1;
        }
        self
    }

    /// Appends a value at explicit `offset` (`0.0..=1.0`).
    #[must_use]
    pub const fn at(self, offset: f32, value: T) -> Self {
        self.push(Keyframe::at(offset, value))
    }

    /// Appends a value at explicit `offset` with segment `easing`.
    #[must_use]
    pub const fn at_eased(self, offset: f32, value: T, easing: Easing) -> Self {
        self.push(Keyframe::at(offset, value).ease(easing))
    }

    /// Number of stops in this track.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Returns whether this track contains no stops.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Compiles this track into a resolved channel-packed [`ResolvedKeyframes`] on the stack.
    #[must_use]
    pub fn resolve(&self) -> ResolvedKeyframes {
        let n = self.len.min(MAX_KEYFRAMES);
        let mut offsets = [None::<f32>; MAX_KEYFRAMES];
        let mut values = [[0.0_f32; MAX_CHANNELS]; MAX_KEYFRAMES];
        let mut easings = [None::<Easing>; MAX_KEYFRAMES];

        for i in 0..n {
            if let Some(frame) = self.frames[i] {
                offsets[i] = frame.offset.filter(|o| o.is_finite()).map(|o| o.clamp(0.0, 1.0));
                frame.value.to_channels(&mut values[i]);
                easings[i] = frame.easing;
            }
        }

        // WAAPI offset spacing: first = 0, last = 1 (single frame = 1), gaps interpolated.
        if n == 1 {
            offsets[0].get_or_insert(1.0);
        } else if n > 1 {
            offsets[0].get_or_insert(0.0);
            offsets[n - 1].get_or_insert(1.0);
        }

        let mut i = 0;
        while i < n {
            if offsets[i].is_some() {
                i += 1;
                continue;
            }
            let start = i - 1;
            let mut end = i;
            while end < n && offsets[end].is_none() {
                end += 1;
            }
            let a = offsets[start].unwrap_or(0.0);
            let b = offsets[end.min(n - 1)].unwrap_or(1.0);
            let span = (end - start) as f32;
            for (k, slot) in offsets.iter_mut().enumerate().take(end).skip(i) {
                *slot = Some(a + (b - a) * ((k - start) as f32 / span));
            }
            i = end;
        }

        // Enforce monotonically non-decreasing offsets (WAAPI rule).
        let mut resolved = ResolvedKeyframes {
            offsets: [0.0; MAX_KEYFRAMES],
            values,
            easings,
            len: n,
            channels: T::CHANNELS,
        };
        let mut last = 0.0_f32;
        for i in 0..n {
            let o = offsets[i].unwrap_or(1.0).max(last);
            last = o;
            resolved.offsets[i] = o;
        }
        resolved
    }

    /// Evaluates this keyframe track at `elapsed` seconds (including delay) with `timing`.
    ///
    /// Returns `(value, finished)`. If the track is empty, returns `None`.
    #[must_use]
    pub fn evaluate(&self, timing: &KeyframeTiming, elapsed: f64) -> Option<(T, bool)> {
        if self.is_empty() {
            return None;
        }
        let resolved = self.resolve();
        let (channels, finished) = resolved.evaluate(timing, elapsed, None);
        Some((T::from_channels(&channels), finished))
    }

    /// Evaluates the static rest state when reduced motion is active: end state for finite
    /// tracks, start state for infinite tracks (matching GPUI & NSH).
    #[must_use]
    pub fn reduced_motion_value(&self, timing: &KeyframeTiming) -> Option<T> {
        if self.is_empty() {
            return None;
        }
        let resolved = self.resolve();
        let channels = resolved.reduced_motion_channels(timing);
        Some(T::from_channels(&channels))
    }
}

/// Stack-packed, WAAPI-resolved keyframe stops ready for O(k) allocation-free evaluation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedKeyframes {
    /// Resolved monotonically non-decreasing offsets in `0.0..=1.0`.
    pub offsets: [f32; MAX_KEYFRAMES],
    /// Channel values per stop.
    pub values: [[f32; MAX_CHANNELS]; MAX_KEYFRAMES],
    /// Optional per-segment easing override.
    pub easings: [Option<Easing>; MAX_KEYFRAMES],
    /// Number of valid stops (`0..=MAX_KEYFRAMES`).
    pub len: usize,
    /// Active channel count (`1..=MAX_CHANNELS`).
    pub channels: usize,
}

impl ResolvedKeyframes {
    /// Returns the resolved start and end channels for `timing` (used for reduced motion
    /// and backwards fill).
    #[must_use]
    pub fn end_channels(
        &self,
        timing: &KeyframeTiming,
    ) -> ([f32; MAX_CHANNELS], [f32; MAX_CHANNELS]) {
        if self.len == 0 {
            return ([0.0; MAX_CHANNELS], [0.0; MAX_CHANNELS]);
        }
        let first = self.values[0];
        let last = self.values[self.len - 1];
        let start = if timing.direction.is_reversed(0) {
            last
        } else {
            first
        };
        let end = match timing.repeat.iterations() {
            Some(0) => start,
            Some(n) => {
                if timing.direction.is_reversed(u64::from(n - 1)) {
                    first
                } else {
                    last
                }
            }
            None => {
                if timing.direction.is_reversed(0) {
                    first
                } else {
                    last
                }
            }
        };
        (start, end)
    }

    /// Returns the static value shown under reduced motion (end for oneshot/finite,
    /// start for infinite loops).
    #[must_use]
    pub fn reduced_motion_channels(&self, timing: &KeyframeTiming) -> [f32; MAX_CHANNELS] {
        let (start, end) = self.end_channels(timing);
        match timing.repeat {
            Repeat::Infinite => start,
            Repeat::Once | Repeat::Count(_) => end,
        }
    }

    /// Evaluates channel values at `elapsed` seconds (including `timing.delay`).
    ///
    /// If `fallback_start` is provided and the first keyframe has `offset > 0.0`,
    /// interpolates from `fallback_start` to the first keyframe (matching CSS/WAAPI).
    #[must_use]
    pub fn evaluate(
        &self,
        timing: &KeyframeTiming,
        elapsed: f64,
        fallback_start: Option<[f32; MAX_CHANNELS]>,
    ) -> ([f32; MAX_CHANNELS], bool) {
        if self.len == 0 {
            return (fallback_start.unwrap_or([0.0; MAX_CHANNELS]), true);
        }
        let (start_ch, end_ch) = self.end_channels(timing);
        let delay = timing.delay.as_secs_f64().max(0.0);
        let active_elapsed = elapsed - delay;

        if active_elapsed < 0.0 {
            // CSS `animation-fill-mode: backwards`: hold the first frame during delay.
            return (start_ch, false);
        }

        let total_iters = timing.repeat.iterations();
        if total_iters == Some(0) {
            return (start_ch, true);
        }

        let dur = timing.duration.as_secs_f64();
        if !dur.is_finite() || dur <= 0.0 {
            return (end_ch, total_iters.is_some());
        }

        if let Some(count) = total_iters {
            let total_dur = dur * f64::from(count);
            if active_elapsed + 1e-9 >= total_dur {
                return (end_ch, true);
            }
        }

        let iter_idx = (active_elapsed / dur).floor() as u64;
        let local_t = ((active_elapsed - (iter_idx as f64) * dur) / dur).clamp(0.0, 1.0) as f32;
        let reversed = timing.direction.is_reversed(iter_idx);
        let sample_t = if reversed { 1.0 - local_t } else { local_t };

        let out = self.sample_iteration(sample_t, timing.easing, fallback_start);
        (out, false)
    }

    fn sample_iteration(
        &self,
        t: f32,
        default_easing: Easing,
        fallback_start: Option<[f32; MAX_CHANNELS]>,
    ) -> [f32; MAX_CHANNELS] {
        let n = self.len;
        if n == 1 {
            let o0 = self.offsets[0];
            if t < o0
                && o0 > 0.0
                && let Some(from) = fallback_start
            {
                let local = (t / o0).clamp(0.0, 1.0);
                let p = default_easing.eval(local);
                return lerp_channels(&from, &self.values[0], p, self.channels);
            }
            return self.values[0];
        }

        // Before first keyframe offset (when first offset > 0).
        if t < self.offsets[0] {
            if let Some(from) = fallback_start
                && self.offsets[0] > 0.0
            {
                let local = (t / self.offsets[0]).clamp(0.0, 1.0);
                let p = default_easing.eval(local);
                return lerp_channels(&from, &self.values[0], p, self.channels);
            }
            return self.values[0];
        }

        // At or after last keyframe offset.
        if t >= self.offsets[n - 1] {
            return self.values[n - 1];
        }

        // Locate segment [i, i + 1] containing `t`.
        let mut seg = 0;
        for i in 0..(n - 1) {
            if t >= self.offsets[i] {
                seg = i;
            }
            if t < self.offsets[i + 1] {
                break;
            }
        }

        let o0 = self.offsets[seg];
        let o1 = self.offsets[seg + 1];
        let span = o1 - o0;
        if span <= 0.0 {
            return self.values[seg + 1];
        }
        let local = ((t - o0) / span).clamp(0.0, 1.0);
        let easing = self.easings[seg].unwrap_or(default_easing);
        let p = easing.eval(local);
        lerp_channels(&self.values[seg], &self.values[seg + 1], p, self.channels)
    }
}

fn lerp_channels(
    a: &[f32; MAX_CHANNELS],
    b: &[f32; MAX_CHANNELS],
    p: f32,
    channels: usize,
) -> [f32; MAX_CHANNELS] {
    let mut out = [0.0; MAX_CHANNELS];
    for i in 0..channels.min(MAX_CHANNELS) {
        out[i] = a[i] + (b[i] - a[i]) * p;
    }
    out
}
