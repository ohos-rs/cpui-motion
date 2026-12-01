//! Allocation-free procedural UI animation effects for CPUI skeletons, spinners,
//! chat typing indicators, radar pings, progress bars, counters, typewriters,
//! marquees, and perceptual Oklab color cycles.
//!
//! Every helper respects [`crate::MotionConfig`], `ui.theme().motion`, and CPUI's
//! multi-pass clock (`ui.elapsed()`), and performs zero heap allocations per frame.

use std::f32::consts::TAU;
use std::hash::Hash;

use cpui::{Color, Ui};

use crate::animatable::OklabColor;
use crate::easing::Easing;
use crate::engine::resolve_runtime_settings;
use crate::ext::MotionUiExt;
use crate::keyframes::{KeyframeTiming, Keyframes};
use crate::tween::Tween;

/// Maximum number of dots returned by [`typing_dots`].
pub const MAX_TYPING_DOTS: usize = 8;

/// Returns a synchronized `0.0..=1.0` skeleton shimmer sweep position (`1400 ms` loop).
///
/// All skeleton placeholders using this helper stay phase-locked across the screen.
/// Under reduced motion, returns a calm resting `0.5` without requesting repaints.
#[must_use]
pub fn shimmer<K: Hash>(ui: &mut Ui<'_>, key: K) -> f32 {
    ui.keyframes(
        ("__cpui_motion_fx_shimmer", key),
        Keyframes::from_values([0.0_f32, 1.0]),
        KeyframeTiming::ms(1400.0).ease(Easing::EASE_IN_OUT_SINE).repeat_synced(),
    )
}

/// Returns a synchronized skeleton placeholder opacity (`0.35..=0.85`, `1500 ms` loop).
#[must_use]
pub fn skeleton_pulse<K: Hash>(ui: &mut Ui<'_>, key: K) -> f32 {
    ui.keyframes(
        ("__cpui_motion_fx_skeleton", key),
        Keyframes::from_values([0.35_f32, 0.85, 0.35]),
        KeyframeTiming::ms(1500.0).ease(Easing::EASE_IN_OUT_SINE).repeat_synced(),
    )
}

/// Returns vertical Y offsets (in logical pixels, negative = up) for up to
/// [`MAX_TYPING_DOTS`] staggered bouncing chat typing dots.
///
/// Under reduced motion, returns `[0.0; MAX_TYPING_DOTS]` with zero repaints.
#[must_use]
pub fn typing_dots<K: Hash>(ui: &mut Ui<'_>, key: K, count: usize) -> [f32; MAX_TYPING_DOTS] {
    let n = count.clamp(1, MAX_TYPING_DOTS);
    let phase = ui.keyframes(
        ("__cpui_motion_fx_typing", key),
        Keyframes::from_values([0.0_f32, 1.0]),
        KeyframeTiming::ms(1050.0).ease(Easing::Linear).repeat_synced(),
    );

    let theme = ui.theme();
    let (reduced, _, _) = resolve_runtime_settings(&theme, None);
    let mut offsets = [0.0_f32; MAX_TYPING_DOTS];
    if reduced {
        return offsets;
    }

    let step = 0.16_f32;
    for (i, slot) in offsets.iter_mut().take(n).enumerate() {
        let local = (phase - i as f32 * step).rem_euclid(1.0);
        // Active bounce during the first 48% of each dot's cycle, resting for the rest.
        if local < 0.48 {
            let u = local / 0.48;
            let wave = (u * std::f32::consts::PI).sin();
            *slot = -6.0 * wave;
        }
    }
    offsets
}

/// Returns a synchronized clockwise spinner rotation angle in degrees (`0.0..360.0`).
#[must_use]
pub fn spinner_angle<K: Hash>(ui: &mut Ui<'_>, key: K, period_ms: f32) -> f32 {
    let ms = if period_ms.is_finite() && period_ms > 0.0 {
        period_ms
    } else {
        900.0
    };
    ui.keyframes(
        ("__cpui_motion_fx_spinner", key),
        Keyframes::from_values([0.0_f32, 360.0]),
        KeyframeTiming::ms(ms).ease(Easing::Linear).repeat_synced(),
    )
}

/// Returns `(scale, opacity)` for an expanding radar / notification ping ring
/// (`scale: 1.0 -> 2.1`, `opacity: 0.75 -> 0.0`, `1400 ms` synced loop).
#[must_use]
pub fn pulse_ring<K: Hash>(ui: &mut Ui<'_>, key: K) -> (f32, f32) {
    let t = ui.keyframes(
        ("__cpui_motion_fx_ping_ring", key),
        Keyframes::from_values([0.0_f32, 1.0]),
        KeyframeTiming::ms(1400.0).ease(Easing::EASE_OUT_CUBIC).repeat_synced(),
    );
    let theme = ui.theme();
    let (reduced, _, _) = resolve_runtime_settings(&theme, None);
    if reduced {
        return (1.0, 0.0);
    }
    let scale = 1.0 + 1.1 * t;
    let opacity = 0.75 * (1.0 - t).clamp(0.0, 1.0);
    (scale, opacity)
}

/// Returns `(start_frac, end_frac)` in `0.0..=1.0` for a Material-style indeterminate
/// linear progress bar (`1600 ms` synced loop).
#[must_use]
pub fn indeterminate_bar<K: Hash>(ui: &mut Ui<'_>, key: K) -> (f32, f32) {
    let t = ui.keyframes(
        ("__cpui_motion_fx_indeterminate", key),
        Keyframes::from_values([0.0_f32, 1.0]),
        KeyframeTiming::ms(1600.0).ease(Easing::Linear).repeat_synced(),
    );
    let theme = ui.theme();
    let (reduced, _, _) = resolve_runtime_settings(&theme, None);
    if reduced {
        return (0.25, 0.75);
    }
    let head = Easing::CubicBezier(0.2, 0.0, 0.0, 1.0).eval((t * 1.25).clamp(0.0, 1.0));
    let tail = Easing::CubicBezier(0.4, 0.0, 0.2, 1.0).eval(((t - 0.25) / 0.75).clamp(0.0, 1.0));
    let start = tail.min(head);
    let end = head.max(start);
    (start, end)
}

/// Smoothly counts up (or down) toward `target` using an exponential ease-out tween
/// (`550 ms`), ideal for KPI cards, metrics, and counters.
///
/// Starts at `0.0` on initial mount and retargets cleanly whenever `target` changes.
#[must_use]
pub fn count_up<K: Hash>(ui: &mut Ui<'_>, key: K, target: f32) -> f32 {
    ui.motion_with(
        ("__cpui_motion_fx_count_up", key),
        target,
        Tween::ms(550.0).ease(Easing::EASE_OUT_EXPO),
    )
    .initial(0.0)
    .get()
}

/// Smoothly reveals `0..=total_chars` characters at `chars_per_sec` from initial mount,
/// snapping immediately to `total_chars` under reduced motion and stopping repaints
/// once complete.
#[must_use]
pub fn typewriter<K: Hash>(
    ui: &mut Ui<'_>,
    key: K,
    total_chars: usize,
    chars_per_sec: f32,
) -> usize {
    if total_chars == 0 {
        return 0;
    }
    let cps = if chars_per_sec.is_finite() && chars_per_sec > 0.0 {
        chars_per_sec
    } else {
        40.0
    };
    let duration_ms = (total_chars as f32 / cps) * 1000.0;
    let progress = ui
        .motion_with(
            ("__cpui_motion_fx_typewriter", key),
            total_chars as f32,
            Tween::ms(duration_ms).ease(Easing::Linear),
        )
        .initial(0.0)
        .get();
    (progress.floor().max(0.0) as usize).min(total_chars)
}

/// Returns a continuously cycling perceptually uniform [`Color`] along an Oklab chroma ring
/// (`period_ms` per full hue rotation, synced to `ui.elapsed()`).
///
/// `lightness` is in `0.0..=1.0` (e.g. `0.68`) and `chroma` is typically `0.10..=0.22`.
#[must_use]
pub fn rainbow_oklab<K: Hash>(
    ui: &mut Ui<'_>,
    key: K,
    period_ms: f32,
    lightness: f32,
    chroma: f32,
) -> Color {
    let ms = if period_ms.is_finite() && period_ms > 0.0 {
        period_ms
    } else {
        4000.0
    };
    let t = ui.keyframes(
        ("__cpui_motion_fx_rainbow", key),
        Keyframes::from_values([0.0_f32, 1.0]),
        KeyframeTiming::ms(ms).ease(Easing::Linear).repeat_synced(),
    );
    let angle = t * TAU;
    let l = lightness.clamp(0.0, 1.0);
    let c = chroma.clamp(0.0, 0.35);
    let a = c * angle.cos();
    let b = c * angle.sin();
    oklab_to_color(l, a, b)
}

/// Returns a continuously scrolling horizontal offset in `0.0..span` moving at
/// `speed_px_per_sec` logical pixels per second (for tickers and marquees).
///
/// Under reduced motion, returns `0.0` without requesting repaints.
#[must_use]
pub fn marquee<K: Hash>(ui: &mut Ui<'_>, key: K, span: f32, speed_px_per_sec: f32) -> f32 {
    if !span.is_finite() || span <= 0.0 || !speed_px_per_sec.is_finite() || speed_px_per_sec <= 0.0
    {
        return 0.0;
    }
    let period_ms = (span / speed_px_per_sec) * 1000.0;
    let t = ui.keyframes(
        ("__cpui_motion_fx_marquee", key),
        Keyframes::from_values([0.0_f32, 1.0]),
        KeyframeTiming::ms(period_ms).ease(Easing::Linear).repeat_synced(),
    );
    let theme = ui.theme();
    let (reduced, _, _) = resolve_runtime_settings(&theme, None);
    if reduced {
        return 0.0;
    }
    t * span
}

fn oklab_to_color(l: f32, a: f32, b: f32) -> Color {
    let mut channels = [0.0_f32; crate::MAX_CHANNELS];
    channels[0] = l;
    channels[1] = a;
    channels[2] = b;
    channels[3] = 1.0;
    <OklabColor as crate::Animatable>::from_channels(&channels).into_color()
}
