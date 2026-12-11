//! Stack-packed animatable types and interpolation primitives.
//!
//! Every [`Animatable`] value flattens into at most [`MAX_CHANNELS`] `f32`
//! scalars on the stack so physics drivers and interpolators run with zero heap
//! allocations.

use std::ops::RangeInclusive;

use cpui::{Color, Corners, Edges, Rect, Shadow, Style};

/// Maximum number of scalar `f32` channels packed into a single [`Animatable`] value.
///
/// Composite tuples exceeding this limit fail to compile via a `const` assertion.
pub const MAX_CHANNELS: usize = 8;

/// A value that can be packed into up to [`MAX_CHANNELS`] independent `f32` channels
/// for allocation-free animation.
///
/// Built-in implementations cover `f32`, `f64`, [`Phase`], [`Color`], [`OklabColor`],
/// [`Corners`], [`Edges`], [`Rect`], [`Shadow`], [`MotionTransform`], fixed `[f32; N]` arrays
/// (`N <= 8`), and 2-, 3-, and 4-element tuples whose total channel count fits in
/// [`MAX_CHANNELS`].
pub trait Animatable: Copy + PartialEq + 'static {
    /// Number of scalar `f32` channels (`1..=MAX_CHANNELS`).
    const CHANNELS: usize;

    /// Packs `self` into `out[..Self::CHANNELS]`.
    fn to_channels(self, out: &mut [f32; MAX_CHANNELS]);

    /// Unpacks `Self` from `channels[..Self::CHANNELS]`.
    fn from_channels(channels: &[f32; MAX_CHANNELS]) -> Self;

    /// Default per-channel settling tolerance.
    ///
    /// Defaults to `0.001`: sub-pixel for logical coordinates and finer than one
    /// 8-bit color step.
    fn epsilon() -> f32 {
        0.001
    }

    /// Linearly interpolates (and extrapolates when `t` leaves `0..=1`) between
    /// `self` and `other`.
    #[must_use]
    fn lerp(self, other: Self, t: f32) -> Self {
        let mut a = [0.0; MAX_CHANNELS];
        let mut b = [0.0; MAX_CHANNELS];
        self.to_channels(&mut a);
        other.to_channels(&mut b);
        let mut out = [0.0; MAX_CHANNELS];
        for i in 0..Self::CHANNELS {
            out[i] = a[i] + (b[i] - a[i]) * t;
        }
        Self::from_channels(&out)
    }
}

/// A value supporting linear interpolation and extrapolation at an unbounded `phase`.
///
/// Matches GPUI's `Interpolate` pattern for driving multiple derived properties
/// from a single [`Phase`].
pub trait Interpolate: Sized {
    /// Resolves the value at `phase`, where `0.0` is `from` and `1.0` is `to`.
    #[must_use]
    fn interpolate(from: Self, to: Self, phase: f32) -> Self;
}

impl<T: Animatable> Interpolate for T {
    fn interpolate(from: Self, to: Self, phase: f32) -> Self {
        from.lerp(to, phase)
    }
}

/// An unbounded animation coordinate, inspired by GPUI's `AnimationPhase`.
///
/// Unlike clamped progress values, a [`Phase`] preserves spring overshoot below
/// `0.0` or above `1.0`, letting derived coordinates bounce naturally while colors
/// or opacities opt into clamping via [`Phase::interpolate_clamped`].
#[derive(Debug, Clone, Copy, Default, PartialEq, PartialOrd)]
pub struct Phase(pub f32);

impl Phase {
    /// Creates a new phase from a scalar coordinate.
    pub const fn new(value: f32) -> Self {
        Self(value)
    }

    /// Returns the raw unbounded scalar coordinate.
    pub const fn value(self) -> f32 {
        self.0
    }

    /// Clamps this phase to `range`.
    #[must_use]
    pub fn clamp(self, range: RangeInclusive<f32>) -> Self {
        let (first, second) = range.into_inner();
        Self(self.0.clamp(first.min(second), first.max(second)))
    }

    /// Interpolates between `from` and `to` using `0.0` and `1.0` as their phase coordinates.
    #[must_use]
    pub fn interpolate<T: Interpolate>(self, from: T, to: T) -> T {
        T::interpolate(from, to, self.0)
    }

    /// Interpolates between `from` and `to`, clamping the phase to `0.0..=1.0`.
    #[must_use]
    pub fn interpolate_clamped<T: Interpolate>(self, from: T, to: T) -> T {
        T::interpolate(from, to, self.0.clamp(0.0, 1.0))
    }

    /// Interpolates between values assigned to arbitrary phase coordinates `range`.
    #[must_use]
    pub fn interpolate_between<T: Interpolate>(
        self,
        range: RangeInclusive<f32>,
        from: T,
        to: T,
    ) -> T {
        let (start, end) = range.into_inner();
        let p = if start == end {
            if self.0 < start { 0.0 } else { 1.0 }
        } else {
            (self.0 - start) / (end - start)
        };
        T::interpolate(from, to, p)
    }

    /// Interpolates over `range` without extrapolating outside it.
    #[must_use]
    pub fn interpolate_between_clamped<T: Interpolate>(
        self,
        range: RangeInclusive<f32>,
        from: T,
        to: T,
    ) -> T {
        let (start, end) = range.into_inner();
        let p = if start == end {
            if self.0 < start { 0.0 } else { 1.0 }
        } else {
            ((self.0 - start) / (end - start)).clamp(0.0, 1.0)
        };
        T::interpolate(from, to, p)
    }
}

impl From<f32> for Phase {
    fn from(value: f32) -> Self {
        Self(value)
    }
}

impl From<bool> for Phase {
    fn from(active: bool) -> Self {
        Self(if active { 1.0 } else { 0.0 })
    }
}

impl Animatable for Phase {
    const CHANNELS: usize = 1;

    fn to_channels(self, out: &mut [f32; MAX_CHANNELS]) {
        out[0] = self.0;
    }

    fn from_channels(channels: &[f32; MAX_CHANNELS]) -> Self {
        Self(channels[0])
    }
}

impl Animatable for f32 {
    const CHANNELS: usize = 1;

    fn to_channels(self, out: &mut [f32; MAX_CHANNELS]) {
        out[0] = self;
    }

    fn from_channels(channels: &[f32; MAX_CHANNELS]) -> Self {
        channels[0]
    }
}

impl Animatable for f64 {
    const CHANNELS: usize = 1;

    fn to_channels(self, out: &mut [f32; MAX_CHANNELS]) {
        out[0] = self as f32;
    }

    fn from_channels(channels: &[f32; MAX_CHANNELS]) -> Self {
        f64::from(channels[0])
    }
}

impl Animatable for Color {
    const CHANNELS: usize = 4;

    fn to_channels(self, out: &mut [f32; MAX_CHANNELS]) {
        out[0] = self.r;
        out[1] = self.g;
        out[2] = self.b;
        out[3] = self.a;
    }

    fn from_channels(channels: &[f32; MAX_CHANNELS]) -> Self {
        Color {
            r: channels[0].clamp(0.0, 1.0),
            g: channels[1].clamp(0.0, 1.0),
            b: channels[2].clamp(0.0, 1.0),
            a: channels[3].clamp(0.0, 1.0),
        }
    }

    fn epsilon() -> f32 {
        1.0 / 512.0
    }
}

/// Wrapper around [`cpui::Color`] that animates in perceptual Oklab color space.
///
/// Interpolating in Oklab avoids muddy gray midpoints when transitioning between
/// saturated hues (such as blue to yellow or red to green) while preserving smooth
/// perceived lightness.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OklabColor(pub Color);

impl OklabColor {
    /// Creates an [`OklabColor`] from a [`cpui::Color`].
    pub const fn new(color: Color) -> Self {
        Self(color)
    }

    /// Creates an opaque [`OklabColor`] from `0xRRGGBB`.
    pub const fn hex(rgb: u32) -> Self {
        Self(Color::hex(rgb))
    }

    /// Unwraps the underlying [`cpui::Color`].
    pub const fn into_color(self) -> Color {
        self.0
    }
}

impl From<Color> for OklabColor {
    fn from(color: Color) -> Self {
        Self(color)
    }
}

impl From<OklabColor> for Color {
    fn from(color: OklabColor) -> Self {
        color.0
    }
}

fn srgb_to_linear(v: f32) -> f32 {
    let v = v.clamp(0.0, 1.0);
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

fn linear_to_srgb(v: f32) -> f32 {
    let v = v.clamp(0.0, 1.0);
    if v <= 0.003_130_8 {
        12.92 * v
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    }
}

fn srgb_to_oklab(c: Color) -> [f32; 4] {
    let r = srgb_to_linear(c.r);
    let g = srgb_to_linear(c.g);
    let b = srgb_to_linear(c.b);

    let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();

    let ok_l = 0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s;
    let ok_a = 1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s;
    let ok_b = 0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s;
    [ok_l, ok_a, ok_b, c.a.clamp(0.0, 1.0)]
}

fn oklab_to_srgb(lab: [f32; 4]) -> Color {
    let (ok_l, ok_a, ok_b, a) = (lab[0], lab[1], lab[2], lab[3]);
    let l_ = ok_l + 0.396_337_78 * ok_a + 0.215_803_76 * ok_b;
    let m_ = ok_l - 0.105_561_346 * ok_a - 0.063_854_17 * ok_b;
    let s_ = ok_l - 0.089_484_18 * ok_a - 1.291_485_5 * ok_b;

    let l = l_ * l_ * l_;
    let m = m_ * m_ * m_;
    let s = s_ * s_ * s_;

    let r = 4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s;
    let g = -1.268_438 * l + 2.609_757_4 * m - 0.341_319_38 * s;
    let b = -0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s;

    Color {
        r: linear_to_srgb(r),
        g: linear_to_srgb(g),
        b: linear_to_srgb(b),
        a: a.clamp(0.0, 1.0),
    }
}

impl Animatable for OklabColor {
    const CHANNELS: usize = 4;

    fn to_channels(self, out: &mut [f32; MAX_CHANNELS]) {
        let lab = srgb_to_oklab(self.0);
        out[0] = lab[0];
        out[1] = lab[1];
        out[2] = lab[2];
        out[3] = lab[3];
    }

    fn from_channels(channels: &[f32; MAX_CHANNELS]) -> Self {
        Self(oklab_to_srgb([
            channels[0],
            channels[1],
            channels[2],
            channels[3],
        ]))
    }

    fn epsilon() -> f32 {
        1.0 / 512.0
    }
}

impl Animatable for Corners {
    const CHANNELS: usize = 4;

    fn to_channels(self, out: &mut [f32; MAX_CHANNELS]) {
        out[0] = self.top_left;
        out[1] = self.top_right;
        out[2] = self.bottom_right;
        out[3] = self.bottom_left;
    }

    fn from_channels(channels: &[f32; MAX_CHANNELS]) -> Self {
        Corners {
            top_left: channels[0].max(0.0),
            top_right: channels[1].max(0.0),
            bottom_right: channels[2].max(0.0),
            bottom_left: channels[3].max(0.0),
        }
    }
}

impl Animatable for Edges {
    const CHANNELS: usize = 4;

    fn to_channels(self, out: &mut [f32; MAX_CHANNELS]) {
        out[0] = self.left;
        out[1] = self.right;
        out[2] = self.top;
        out[3] = self.bottom;
    }

    fn from_channels(channels: &[f32; MAX_CHANNELS]) -> Self {
        Edges {
            left: channels[0],
            right: channels[1],
            top: channels[2],
            bottom: channels[3],
        }
    }
}

impl Animatable for Rect {
    const CHANNELS: usize = 4;

    fn to_channels(self, out: &mut [f32; MAX_CHANNELS]) {
        out[0] = self.x;
        out[1] = self.y;
        out[2] = self.w;
        out[3] = self.h;
    }

    fn from_channels(channels: &[f32; MAX_CHANNELS]) -> Self {
        Rect {
            x: channels[0],
            y: channels[1],
            w: channels[2].max(0.0),
            h: channels[3].max(0.0),
        }
    }
}

impl Animatable for Shadow {
    const CHANNELS: usize = 6;

    fn to_channels(self, out: &mut [f32; MAX_CHANNELS]) {
        out[0] = self.blur;
        out[1] = self.offset;
        out[2] = self.color.r;
        out[3] = self.color.g;
        out[4] = self.color.b;
        out[5] = self.color.a;
    }

    fn from_channels(channels: &[f32; MAX_CHANNELS]) -> Self {
        Shadow {
            blur: channels[0].max(0.0),
            offset: channels[1],
            color: Color {
                r: channels[2].clamp(0.0, 1.0),
                g: channels[3].clamp(0.0, 1.0),
                b: channels[4].clamp(0.0, 1.0),
                a: channels[5].clamp(0.0, 1.0),
            },
        }
    }
}

/// Bundle of visual motion channels shared across containers, presets, presence,
/// and canvas drawing.
///
/// - [`offset_x`](Self::offset_x), [`offset_y`](Self::offset_y), and [`opacity`](Self::opacity)
///   apply directly to any CPUI [`Style`] or [`cpui::Container`].
/// - [`scale_x`](Self::scale_x), [`scale_y`](Self::scale_y), and [`rotation`](Self::rotation)
///   (in degrees clockwise) drive geometric transforms in [`cpui::Canvas`] or sized rectangles
///   via [`Self::transform_rect`] and [`Self::transform_point`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MotionTransform {
    /// Horizontal offset in logical pixels.
    pub offset_x: f32,
    /// Vertical offset in logical pixels.
    pub offset_y: f32,
    /// Opacity multiplier in `0.0..=1.0`.
    pub opacity: f32,
    /// Horizontal scale factor (`1.0` at rest).
    pub scale_x: f32,
    /// Vertical scale factor (`1.0` at rest).
    pub scale_y: f32,
    /// Clockwise rotation in degrees (`0.0` at rest).
    pub rotation: f32,
}

impl Default for MotionTransform {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl MotionTransform {
    /// The resting transform (no offset, full opacity, unit scale, zero rotation).
    pub const IDENTITY: Self = Self {
        offset_x: 0.0,
        offset_y: 0.0,
        opacity: 1.0,
        scale_x: 1.0,
        scale_y: 1.0,
        rotation: 0.0,
    };

    /// Sets horizontal and vertical translation offsets in logical pixels.
    #[must_use]
    pub const fn with_offset(mut self, x: f32, y: f32) -> Self {
        self.offset_x = x;
        self.offset_y = y;
        self
    }

    /// Sets the opacity multiplier (`0.0..=1.0`).
    #[must_use]
    pub const fn with_opacity(mut self, opacity: f32) -> Self {
        self.opacity = opacity;
        self
    }

    /// Sets uniform horizontal and vertical scale.
    #[must_use]
    pub const fn with_scale(mut self, scale: f32) -> Self {
        self.scale_x = scale;
        self.scale_y = scale;
        self
    }

    /// Sets independent horizontal and vertical scale factors.
    #[must_use]
    pub const fn with_scale_xy(mut self, scale_x: f32, scale_y: f32) -> Self {
        self.scale_x = scale_x;
        self.scale_y = scale_y;
        self
    }

    /// Sets clockwise rotation in degrees.
    #[must_use]
    pub const fn with_rotation(mut self, degrees: f32) -> Self {
        self.rotation = degrees;
        self
    }

    /// Applies offset and opacity to a CPUI [`Style`], compounding with any existing
    /// offset and opacity on `style`.
    #[must_use]
    pub fn apply_to_style(self, mut style: Style) -> Style {
        style.offset = (
            style.offset.0 + self.offset_x,
            style.offset.1 + self.offset_y,
        );
        style.opacity = (style.opacity * self.opacity).clamp(0.0, 1.0);
        style
    }

    /// Transforms an axis-aligned [`Rect`] by scaling about its center and applying
    /// [`offset_x`](Self::offset_x) and [`offset_y`](Self::offset_y).
    #[must_use]
    pub fn transform_rect(self, rect: Rect) -> Rect {
        let cx = rect.x + rect.w * 0.5;
        let cy = rect.y + rect.h * 0.5;
        let w = (rect.w * self.scale_x).max(0.0);
        let h = (rect.h * self.scale_y).max(0.0);
        Rect::new(
            cx - w * 0.5 + self.offset_x,
            cy - h * 0.5 + self.offset_y,
            w,
            h,
        )
    }

    /// Transforms a 2D point about `origin` (scale, then clockwise rotation, then translation).
    ///
    /// Useful for drawing rotated/scaled geometry inside [`cpui::Painter`] or [`cpui::Frame`].
    #[must_use]
    pub fn transform_point(self, origin: (f32, f32), point: (f32, f32)) -> (f32, f32) {
        let sx = (point.0 - origin.0) * self.scale_x;
        let sy = (point.1 - origin.1) * self.scale_y;
        let (sin, cos) = self.rotation.to_radians().sin_cos();
        (
            origin.0 + sx * cos - sy * sin + self.offset_x,
            origin.1 + sx * sin + sy * cos + self.offset_y,
        )
    }
}

impl Animatable for MotionTransform {
    const CHANNELS: usize = 6;

    fn to_channels(self, out: &mut [f32; MAX_CHANNELS]) {
        out[0] = self.offset_x;
        out[1] = self.offset_y;
        out[2] = self.opacity;
        out[3] = self.scale_x;
        out[4] = self.scale_y;
        out[5] = self.rotation;
    }

    fn from_channels(channels: &[f32; MAX_CHANNELS]) -> Self {
        Self {
            offset_x: channels[0],
            offset_y: channels[1],
            opacity: channels[2].clamp(0.0, 1.0),
            scale_x: channels[3],
            scale_y: channels[4],
            rotation: channels[5],
        }
    }
}

macro_rules! impl_array_animatable {
    ($($n:literal),* $(,)?) => {
        $(
            impl Animatable for [f32; $n] {
                const CHANNELS: usize = $n;

                fn to_channels(self, out: &mut [f32; MAX_CHANNELS]) {
                    out[..$n].copy_from_slice(&self);
                }

                fn from_channels(channels: &[f32; MAX_CHANNELS]) -> Self {
                    let mut out = [0.0; $n];
                    out.copy_from_slice(&channels[..$n]);
                    out
                }
            }
        )*
    };
}

impl_array_animatable!(1, 2, 3, 4, 5, 6, 7, 8);

impl<A: Animatable, B: Animatable> Animatable for (A, B) {
    const CHANNELS: usize = {
        assert!(
            A::CHANNELS + B::CHANNELS <= MAX_CHANNELS,
            "Animatable tuple exceeds MAX_CHANNELS (8)"
        );
        A::CHANNELS + B::CHANNELS
    };

    fn to_channels(self, out: &mut [f32; MAX_CHANNELS]) {
        let mut a = [0.0; MAX_CHANNELS];
        let mut b = [0.0; MAX_CHANNELS];
        self.0.to_channels(&mut a);
        self.1.to_channels(&mut b);
        out[..A::CHANNELS].copy_from_slice(&a[..A::CHANNELS]);
        out[A::CHANNELS..A::CHANNELS + B::CHANNELS].copy_from_slice(&b[..B::CHANNELS]);
    }

    fn from_channels(channels: &[f32; MAX_CHANNELS]) -> Self {
        let mut a = [0.0; MAX_CHANNELS];
        let mut b = [0.0; MAX_CHANNELS];
        a[..A::CHANNELS].copy_from_slice(&channels[..A::CHANNELS]);
        b[..B::CHANNELS].copy_from_slice(&channels[A::CHANNELS..A::CHANNELS + B::CHANNELS]);
        (A::from_channels(&a), B::from_channels(&b))
    }

    fn epsilon() -> f32 {
        A::epsilon().min(B::epsilon())
    }
}

impl<A: Animatable, B: Animatable, C: Animatable> Animatable for (A, B, C) {
    const CHANNELS: usize = {
        assert!(
            A::CHANNELS + B::CHANNELS + C::CHANNELS <= MAX_CHANNELS,
            "Animatable tuple exceeds MAX_CHANNELS (8)"
        );
        A::CHANNELS + B::CHANNELS + C::CHANNELS
    };

    fn to_channels(self, out: &mut [f32; MAX_CHANNELS]) {
        let mut a = [0.0; MAX_CHANNELS];
        let mut b = [0.0; MAX_CHANNELS];
        let mut c = [0.0; MAX_CHANNELS];
        self.0.to_channels(&mut a);
        self.1.to_channels(&mut b);
        self.2.to_channels(&mut c);
        let o1 = A::CHANNELS;
        let o2 = o1 + B::CHANNELS;
        out[..o1].copy_from_slice(&a[..A::CHANNELS]);
        out[o1..o2].copy_from_slice(&b[..B::CHANNELS]);
        out[o2..o2 + C::CHANNELS].copy_from_slice(&c[..C::CHANNELS]);
    }

    fn from_channels(channels: &[f32; MAX_CHANNELS]) -> Self {
        let mut a = [0.0; MAX_CHANNELS];
        let mut b = [0.0; MAX_CHANNELS];
        let mut c = [0.0; MAX_CHANNELS];
        let o1 = A::CHANNELS;
        let o2 = o1 + B::CHANNELS;
        a[..A::CHANNELS].copy_from_slice(&channels[..o1]);
        b[..B::CHANNELS].copy_from_slice(&channels[o1..o2]);
        c[..C::CHANNELS].copy_from_slice(&channels[o2..o2 + C::CHANNELS]);
        (
            A::from_channels(&a),
            B::from_channels(&b),
            C::from_channels(&c),
        )
    }

    fn epsilon() -> f32 {
        A::epsilon().min(B::epsilon()).min(C::epsilon())
    }
}

impl<A: Animatable, B: Animatable, C: Animatable, D: Animatable> Animatable for (A, B, C, D) {
    const CHANNELS: usize = {
        assert!(
            A::CHANNELS + B::CHANNELS + C::CHANNELS + D::CHANNELS <= MAX_CHANNELS,
            "Animatable tuple exceeds MAX_CHANNELS (8)"
        );
        A::CHANNELS + B::CHANNELS + C::CHANNELS + D::CHANNELS
    };

    fn to_channels(self, out: &mut [f32; MAX_CHANNELS]) {
        let mut a = [0.0; MAX_CHANNELS];
        let mut b = [0.0; MAX_CHANNELS];
        let mut c = [0.0; MAX_CHANNELS];
        let mut d = [0.0; MAX_CHANNELS];
        self.0.to_channels(&mut a);
        self.1.to_channels(&mut b);
        self.2.to_channels(&mut c);
        self.3.to_channels(&mut d);
        let o1 = A::CHANNELS;
        let o2 = o1 + B::CHANNELS;
        let o3 = o2 + C::CHANNELS;
        out[..o1].copy_from_slice(&a[..A::CHANNELS]);
        out[o1..o2].copy_from_slice(&b[..B::CHANNELS]);
        out[o2..o3].copy_from_slice(&c[..C::CHANNELS]);
        out[o3..o3 + D::CHANNELS].copy_from_slice(&d[..D::CHANNELS]);
    }

    fn from_channels(channels: &[f32; MAX_CHANNELS]) -> Self {
        let mut a = [0.0; MAX_CHANNELS];
        let mut b = [0.0; MAX_CHANNELS];
        let mut c = [0.0; MAX_CHANNELS];
        let mut d = [0.0; MAX_CHANNELS];
        let o1 = A::CHANNELS;
        let o2 = o1 + B::CHANNELS;
        let o3 = o2 + C::CHANNELS;
        a[..A::CHANNELS].copy_from_slice(&channels[..o1]);
        b[..B::CHANNELS].copy_from_slice(&channels[o1..o2]);
        c[..C::CHANNELS].copy_from_slice(&channels[o2..o3]);
        d[..D::CHANNELS].copy_from_slice(&channels[o3..o3 + D::CHANNELS]);
        (
            A::from_channels(&a),
            B::from_channels(&b),
            C::from_channels(&c),
            D::from_channels(&d),
        )
    }

    fn epsilon() -> f32 {
        A::epsilon().min(B::epsilon()).min(C::epsilon()).min(D::epsilon())
    }
}
