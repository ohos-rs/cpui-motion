//! Mathematical verification of closed-form springs, tweens, easings, inertia,
//! keyframes, Oklab color conversion, presets, stagger, and parameter sanitization.

use std::time::Duration;

use cpui::{Color, Corners, Rect};
use cpui_motion::{
    Animatable, Curve, DiffClamp, EaseMode, Easing, Extrapolate, Inertia, Keyframe, KeyframeTiming,
    Keyframes, MAX_CHANNELS, MotionTransform, MotionValue, OklabColor, Orchestration, Phase,
    PlaybackDirection, Repeat, Sequence, Spring, SpringState, Stagger, StaggerFrom, StepPosition,
    Tween, VelocityTracker, When, interpolate_oklab_colors, interpolate_range, sample_decay,
    sample_easing, sample_spring, stagger_steps,
};

fn mul2x2(a: [[f64; 2]; 2], b: [[f64; 2]; 2]) -> [[f64; 2]; 2] {
    [
        [
            a[0][0] * b[0][0] + a[0][1] * b[1][0],
            a[0][0] * b[0][1] + a[0][1] * b[1][1],
        ],
        [
            a[1][0] * b[0][0] + a[1][1] * b[1][0],
            a[1][0] * b[0][1] + a[1][1] * b[1][1],
        ],
    ]
}

#[test]
fn spring_propagators_compose_and_match_exact_determinant() {
    for damping_ratio in [0.35, 1.0, 1.75, 8.0] {
        let w0 = 12.0_f32;
        let spring = Spring::new(w0 * w0, 2.0 * damping_ratio * w0, 1.0);
        let p1 = spring.propagator(0.013);
        let p2 = spring.propagator(0.021);
        let combined = mul2x2(p2, p1);
        let direct = spring.propagator(0.034);

        for r in 0..2 {
            for c in 0..2 {
                assert!(
                    (combined[r][c] - direct[r][c]).abs() < 1e-9,
                    "zeta={damping_ratio}: {combined:?} != {direct:?}"
                );
            }
        }

        let det = direct[0][0] * direct[1][1] - direct[0][1] * direct[1][0];
        let (w0_eff, zeta_eff) = spring.canonical();
        let expected = (-2.0 * zeta_eff * w0_eff * 0.034).exp();
        assert!((det - expected).abs() < 1e-9);
    }
}

#[test]
fn spring_step_preserves_semigroup_and_analytic_velocity() {
    let initial = SpringState {
        position: -3.0,
        velocity: 5.0,
    };
    for damping in [4.0, 20.0, 45.0] {
        let spring = Spring::new(100.0, damping, 1.0);
        let stepped = spring.step(spring.step(initial, 7.0, 0.013), 7.0, 0.021);
        let direct = spring.step(initial, 7.0, 0.034);
        assert!((stepped.position - direct.position).abs() < 1e-4);
        assert!((stepped.velocity - direct.velocity).abs() < 1e-4);
    }

    // Analytic velocity agrees with numerical derivative on underdamped overshoot.
    let spring = Spring::new(200.0, 5.0, 1.0);
    let mut max_pos = 0.0_f32;
    let mut prev = 0.0_f32;
    for step in 1..=1000 {
        let t = step as f32 * 0.001;
        let state = spring.step(SpringState::default(), 1.0, t);
        max_pos = max_pos.max(state.position);
        let numeric_vel = (state.position - prev) / 0.001;
        assert!(
            (numeric_vel - state.velocity).abs() < 0.5,
            "at t={t}: numeric={numeric_vel}, analytic={}",
            state.velocity
        );
        prev = state.position;
    }
    assert!(
        max_pos > 1.2,
        "underdamped spring should overshoot: {max_pos}"
    );
}

#[test]
fn strongly_overdamped_spring_never_overflows() {
    // ζ = 15 over a long dt would overflow cosh(ω_d * t) in naive formulas.
    let spring = Spring::new(100.0, 300.0, 1.0);
    for dt in [0.016, 1.0, 10.0, 100.0, 1000.0] {
        let state = spring.step(
            SpringState {
                position: 0.0,
                velocity: 50.0,
            },
            1.0,
            dt,
        );
        assert!(state.position.is_finite(), "overflow at dt={dt}: {state:?}");
        assert!(state.velocity.is_finite(), "overflow at dt={dt}: {state:?}");
    }
    let settled = spring.step(SpringState::default(), 1.0, 50.0);
    assert!((settled.position - 1.0).abs() < 1e-3);
}

#[test]
fn spring_ramp_tracks_steady_state_lag() {
    let w0 = 10.0_f32;
    let zeta = 0.8_f32;
    let target_vel = 3.0_f32;
    let spring = Spring::new(w0 * w0, 2.0 * zeta * w0, 1.0);
    let lag = -2.0 * zeta * target_vel / w0;
    let state = SpringState {
        position: lag,
        velocity: target_vel,
    };
    let next = spring.step_ramp(state, 0.0, target_vel, 0.25);
    assert!((next.position - (target_vel * 0.25 + lag)).abs() < 1e-4);
    assert!((next.velocity - target_vel).abs() < 1e-4);
}

#[test]
fn spring_settle_time_is_conservative_and_undamped_is_max() {
    let init = SpringState {
        position: -2.0,
        velocity: 4.0,
    };
    for damping in [4.0, 20.0, 40.0] {
        let spring = Spring::new(100.0, damping, 1.0);
        let settle = spring.settle_time(init, 3.0, 0.001);
        assert_ne!(settle, Duration::MAX);
        for extra in [0.0, 0.1, 1.0] {
            let st = spring.step(init, 3.0, settle.as_secs_f32() + extra);
            assert!(
                spring.is_settled(st, 3.0, 0.001),
                "damping={damping} extra={extra} st={st:?}"
            );
        }
    }

    let undamped = Spring::new(100.0, 0.0, 1.0);
    assert_eq!(
        undamped.settle_time(SpringState::default(), 1.0, 0.001),
        Duration::MAX
    );
}

#[test]
fn spring_perceptual_constructors_match_expected_damping() {
    let crit = Spring::from_response_damping(300.0, 1.0);
    let (_, zeta) = crit.canonical();
    assert!((zeta - 1.0).abs() < 1e-5);

    let bouncy = Spring::from_duration_bounce(Duration::from_millis(400), 0.4);
    let (_, zeta_b) = bouncy.canonical();
    assert!((zeta_b - 0.6).abs() < 1e-5);

    let overdamped = Spring::from_duration_bounce(Duration::from_millis(400), -0.5);
    let (_, zeta_o) = overdamped.canonical();
    assert!((zeta_o - 2.0).abs() < 1e-5);

    let samples = sample_spring(0.0, 100.0, Spring::snappy(), 60.0);
    assert!(samples.len() > 5);
    assert_eq!(*samples.first().unwrap(), 0.0);
    assert_eq!(*samples.last().unwrap(), 100.0);
}

#[test]
fn invalid_parameters_sanitize_without_nan_or_infinite_loops() {
    let bad_spring = Spring::new(0.0, f32::NAN, -1.0).with_velocity(f32::INFINITY);
    let mut mv = MotionValue::new(10.0_f32);
    mv.spring_to(f32::NAN, bad_spring);
    let v = mv.step(Duration::from_millis(16));
    assert!(v.is_finite());
    assert!(mv.is_settled());

    let bad_tween = Tween::ms(f32::NAN).ease(Easing::CubicBezier(f32::NAN, 0.0, 1.0, 1.0));
    mv.tween_to(50.0, bad_tween);
    let v = mv.step(Duration::from_millis(16));
    assert_eq!(v, 50.0);
    assert!(mv.is_settled());

    let bad_inertia = Inertia::new()
        .with_velocity(f32::NAN)
        .deceleration(f32::NAN)
        .bounds(f32::NAN, f32::NAN)
        .bounce(f32::NAN);
    let (p, vel, done) = bad_inertia.step(5.0, f32::INFINITY, 0.016);
    assert!(p.is_finite() && vel.is_finite() && done);
}

#[test]
fn easing_curves_bezier_steps_and_sampling() {
    for e in [
        Easing::Linear,
        Easing::Ease,
        Easing::EaseIn,
        Easing::EaseOut,
        Easing::EaseInOut,
        Easing::EASE_OUT_EXPO,
        Easing::EASE_OUT_QUAD,
        Easing::EASE_OUT_CUBIC,
        Easing::EASE_OUT_QUINT,
        Easing::Curve(Curve::Sine, EaseMode::InOut),
        Easing::Curve(Curve::Circ, EaseMode::Out),
    ] {
        assert!(e.eval(0.0).abs() < 1e-4, "{e:?} at 0");
        assert!((e.eval(1.0) - 1.0).abs() < 1e-4, "{e:?} at 1");
        let samples = sample_easing(e, 50);
        assert_eq!(samples.len(), 50);
        for pair in samples.windows(2) {
            assert!(pair[1] >= pair[0] - 1e-4, "{e:?} not monotonic");
        }
    }

    // Overshooting bezier is unclamped.
    assert!(Easing::EASE_OUT_BACK.eval(0.5) > 1.0);

    // CSS steps().
    assert_eq!(Easing::steps_with(4, StepPosition::JumpEnd).eval(0.0), 0.0);
    assert_eq!(
        Easing::steps_with(4, StepPosition::JumpEnd).eval(0.26),
        0.25
    );
    assert_eq!(
        Easing::steps_with(4, StepPosition::JumpStart).eval(0.0),
        0.25
    );
    assert_eq!(Easing::steps_with(4, StepPosition::JumpNone).eval(0.0), 0.0);
    assert!((Easing::steps_with(4, StepPosition::JumpNone).eval(0.26) - 1.0 / 3.0).abs() < 1e-5);
    assert!((Easing::steps_with(4, StepPosition::JumpBoth).eval(0.0) - 0.2).abs() < 1e-5);

    // Reversed cubic-bezier identity: e.reversed().eval(t) == 1 - e.eval(1 - t).
    let bez = Easing::CubicBezier(0.2, 0.8, 0.3, 1.0);
    for i in 0..=10 {
        let t = i as f32 / 10.0;
        let a = bez.reversed().eval(t);
        let b = 1.0 - bez.eval(1.0 - t);
        assert!((a - b).abs() < 1e-3, "t={t}: {a} != {b}");
    }
}

#[test]
fn tween_directions_and_repeats() {
    let rev = Tween::ms(200.0)
        .ease(Easing::Curve(Curve::Quad, EaseMode::In))
        .direction(PlaybackDirection::Reverse);
    // At t = 0.05s (25% through reverse), value matches forward at 75%: 0.75^2 = 0.5625.
    let (p, done) = rev.evaluate(0.05);
    assert!(!done);
    assert!((p - 0.5625).abs() < 1e-4, "p={p}");
    let (end, done) = rev.evaluate(0.25);
    assert!(done && end == 0.0);

    let yoyo = Tween::ms(100.0).ease(Easing::Linear).repeat(Repeat::Count(2)).yoyo();
    assert!((yoyo.evaluate(0.05).0 - 0.5).abs() < 1e-4);
    assert!((yoyo.evaluate(0.15).0 - 0.5).abs() < 1e-4);
    let (end, done) = yoyo.evaluate(0.25);
    assert!(done && end == 0.0);
}

#[test]
fn inertia_closed_form_and_bounded_bounces_are_framerate_independent() {
    let inertia = Inertia::new().deceleration(0.995);
    let rest = inertia.rest_time(1000.0);
    assert!(rest > Duration::from_millis(100));
    let projected = inertia.project_target(10.0, 1000.0);
    let (end, vel, done) = inertia.step(10.0, 1000.0, rest.as_secs_f64() + 1.0);
    assert!(done && vel == 0.0);
    assert!(
        (end - projected).abs() < 1.0,
        "end={end} projected={projected}"
    );

    // Bounded bounce: single large step matches many small steps!
    let bouncing = Inertia::new().deceleration(0.998).bounds(0.0, 100.0).bounce(0.7);
    let (big_p, big_v, _) = bouncing.step(50.0, 2000.0, 0.200);
    let (mut p, mut v) = (50.0, 2000.0);
    for _ in 0..20 {
        let (np, nv, _) = bouncing.step(p, v, 0.010);
        p = np;
        v = nv;
    }
    assert!((big_p - p).abs() < 0.2, "big={big_p} stepped={p}");
    assert!((big_v - v).abs() < 2.0, "big_v={big_v} stepped_v={v}");

    // Zero bounce clamps cleanly at the bound.
    let clamped = Inertia::new().bounds(0.0, 100.0).bounce(0.0);
    let (p, v, done) = clamped.step(80.0, 2000.0, 0.2);
    assert_eq!((p, v, done), (100.0, 0.0, true));

    let samples = sample_decay(0.0, 500.0, Inertia::new(), 60.0);
    assert!(samples.len() > 5);
}

#[test]
fn keyframes_waapi_offsets_backwards_fill_and_alternate() {
    let kf = Keyframes::from_keyframes([
        Keyframe::new(0.0_f32),
        Keyframe::new(50.0),
        Keyframe::at(0.75, 100.0),
        Keyframe::new(0.0),
    ]);
    let resolved = kf.resolve();
    assert_eq!(resolved.len, 4);
    assert!((resolved.offsets[0] - 0.0).abs() < 1e-5);
    assert!((resolved.offsets[1] - 0.375).abs() < 1e-5);
    assert!((resolved.offsets[2] - 0.75).abs() < 1e-5);
    assert!((resolved.offsets[3] - 1.0).abs() < 1e-5);

    // Backwards fill holds frame 0 during delay.
    let timing = KeyframeTiming::ms(200.0).delay_ms(100.0).ease(Easing::Linear);
    let kf2 = Keyframes::from_values([10.0_f32, 110.0]);
    let (v_delay, done) = kf2.evaluate(&timing, 0.05).unwrap();
    assert!(!done && (v_delay - 10.0).abs() < 1e-4);
    let (v_mid, done) = kf2.evaluate(&timing, 0.20).unwrap();
    assert!(!done && (v_mid - 60.0).abs() < 1e-4);
    let (v_end, done) = kf2.evaluate(&timing, 0.35).unwrap();
    assert!(done && (v_end - 110.0).abs() < 1e-4);

    // Reduced motion: oneshot lands on end, infinite stays on start.
    assert_eq!(kf2.reduced_motion_value(&timing), Some(110.0));
    assert_eq!(kf2.reduced_motion_value(&timing.infinite()), Some(10.0));
}

#[test]
fn oklab_round_trip_and_composite_animatable_channels() {
    for hex in [
        0x000000, 0xffffff, 0x2563eb, 0xdc2626, 0x16a34a, 0xf59e0b, 0x7c5cff,
    ] {
        let orig = Color::hex(hex).alpha(0.75);
        let ok = OklabColor(orig);
        let mut ch = [0.0; MAX_CHANNELS];
        ok.to_channels(&mut ch);
        let back = OklabColor::from_channels(&ch).into_color();
        assert!(
            (orig.r - back.r).abs() < 1e-4,
            "hex={hex:#x}: {orig:?} != {back:?}"
        );
        assert!((orig.g - back.g).abs() < 1e-4);
        assert!((orig.b - back.b).abs() < 1e-4);
        assert!((orig.a - back.a).abs() < 1e-5);
    }

    // Tuple packing/unpacking: (f32, Rect, f32) = 6 channels.
    let tuple = (12.5_f32, Rect::new(1.0, 2.0, 30.0, 40.0), 0.8_f32);
    let mut ch = [0.0; MAX_CHANNELS];
    tuple.to_channels(&mut ch);
    assert_eq!(<(f32, Rect, f32)>::from_channels(&ch), tuple);

    // Phase overshoot & clamped interpolation.
    let phase = Phase(1.5);
    assert_eq!(phase.interpolate(0.0_f32, 100.0), 150.0);
    assert_eq!(phase.interpolate_clamped(0.0_f32, 100.0), 100.0);
    assert_eq!(phase.interpolate_between(1.0..=2.0, 10.0_f32, 20.0), 15.0);

    // Oklab color ramp midpoint preserves brightness better than muddy sRGB.
    let mid = interpolate_oklab_colors(
        0.5,
        &[0.0, 1.0],
        &[Color::hex(0x2563eb), Color::hex(0xfacc15)],
    );
    assert!(mid.g > 0.5, "oklab midpoint should stay luminous: {mid:?}");

    // Per-corner Corners animatable roundtrip, clamping, and interpolation.
    let corners = Corners {
        top_left: 4.0,
        top_right: 8.0,
        bottom_right: 12.0,
        bottom_left: 0.0,
    };
    let mut corner_ch = [0.0; MAX_CHANNELS];
    corners.to_channels(&mut corner_ch);
    assert_eq!(Corners::from_channels(&corner_ch), corners);
    let mid_corners = Corners::all(0.0).lerp(corners, 0.5);
    assert_eq!(
        mid_corners,
        Corners {
            top_left: 2.0,
            top_right: 4.0,
            bottom_right: 6.0,
            bottom_left: 0.0,
        }
    );

    // MotionTransform point rotation 90 degrees clockwise about origin.
    let rot = MotionTransform::IDENTITY.with_rotation(90.0);
    let p = rot.transform_point((0.0, 0.0), (10.0, 0.0));
    assert!(p.0.abs() < 1e-4 && (p.1 - 10.0).abs() < 1e-4);
}

#[cfg(feature = "effects")]
#[test]
fn all_effects_are_well_formed() {
    use cpui_motion::{Effect, MotionKind};

    let id = MotionTransform::IDENTITY;
    for &effect in Effect::ALL {
        let spec = effect.spec();
        assert!(!spec.keyframes.is_empty(), "effect {} empty", effect.name());
        let start = spec.start_transform();
        let end = spec.end_transform();
        match effect.kind() {
            MotionKind::Enter => {
                assert_eq!(
                    end,
                    id,
                    "enter effect {} must end at IDENTITY",
                    effect.name()
                );
                assert_ne!(
                    start,
                    id,
                    "enter effect {} should not start at IDENTITY",
                    effect.name()
                );
                assert_eq!(spec.timing.repeat, Repeat::Once);
            }
            MotionKind::Exit => {
                assert_eq!(
                    start,
                    id,
                    "exit effect {} must start at IDENTITY",
                    effect.name()
                );
                assert_ne!(
                    end,
                    id,
                    "exit effect {} should not end at IDENTITY",
                    effect.name()
                );
                assert_eq!(spec.timing.repeat, Repeat::Once);
            }
            MotionKind::Attention => {
                assert_eq!(
                    start,
                    id,
                    "attention effect {} must start at IDENTITY",
                    effect.name()
                );
                assert_eq!(
                    end,
                    id,
                    "attention effect {} must end at IDENTITY",
                    effect.name()
                );
                assert_eq!(spec.timing.repeat, Repeat::Once);
            }
            MotionKind::Loop => {
                assert_eq!(
                    spec.timing.repeat,
                    Repeat::Infinite,
                    "loop effect {} must be infinite",
                    effect.name()
                );
            }
        }
    }
}

#[test]
fn interpolation_diff_clamp_sequence_stagger_and_velocity_tracker() {
    // interpolate_range
    assert_eq!(
        interpolate_range(-5.0, &[0.0, 10.0], &[100.0, 200.0], Extrapolate::Clamp),
        100.0
    );
    assert_eq!(
        interpolate_range(-5.0, &[0.0, 10.0], &[100.0, 200.0], Extrapolate::Extend),
        50.0
    );
    assert_eq!(
        interpolate_range(-5.0, &[0.0, 10.0], &[100.0, 200.0], Extrapolate::Identity),
        -5.0
    );
    assert_eq!(
        interpolate_range(5.0, &[0.0, 10.0], &[100.0, 200.0], Extrapolate::Clamp),
        150.0
    );

    // DiffClamp
    let mut header = DiffClamp::new(0.0, 56.0);
    assert_eq!(header.feed(0.0), 0.0);
    assert_eq!(header.feed(200.0), 56.0);
    // Scrolling up by 20 immediately reveals 20 px of header even at scroll y=180.
    assert_eq!(header.feed(180.0), 36.0);
    header.settle(1.0, Duration::from_millis(200));
    let (v, active) = header.step_settle(1.25, false);
    assert!(!active && (v - 56.0).abs() < 1e-3);

    // Sequence
    let mut seq = Sequence::new(0.0_f32)
        .then(100.0, Tween::ms(100.0).ease(Easing::Linear))
        .delay(Duration::from_millis(50))
        .then(0.0, Tween::ms(100.0).ease(Easing::Linear));
    assert!((seq.step(Duration::from_millis(50)) - 50.0).abs() < 1.0);
    assert!((seq.step(Duration::from_millis(60)) - 100.0).abs() < 1.0);
    assert!((seq.step(Duration::from_millis(90)) - 50.0).abs() < 5.0);
    assert!((seq.step(Duration::from_millis(100)) - 0.0).abs() < 1e-3);
    assert!(!seq.is_running());

    // Stagger
    assert_eq!(stagger_steps(0, 4, StaggerFrom::Center), 1);
    assert_eq!(stagger_steps(1, 4, StaggerFrom::Center), 0);
    assert_eq!(stagger_steps(2, 4, StaggerFrom::Center), 0);
    assert_eq!(stagger_steps(3, 4, StaggerFrom::Center), 1);

    let st = Stagger::ms(50.0).cap(3);
    assert_eq!(st.delay_for(10, 20), Duration::from_millis(150));

    let orch = Orchestration::new()
        .when(When::BeforeChildren)
        .parent_duration(Duration::from_millis(100))
        .delay_children(Duration::from_millis(20))
        .stagger_children(Duration::from_millis(30));
    assert_eq!(orch.parent_delay(3), Duration::ZERO);
    assert_eq!(orch.child_delay(0, 3), Duration::from_millis(120));
    assert_eq!(orch.child_delay(2, 3), Duration::from_millis(180));

    // VelocityTracker
    let mut tracker = VelocityTracker::new();
    tracker.record(0.0, (0.0, 0.0));
    tracker.record(0.05, (50.0, -25.0));
    let (vx, vy) = tracker.velocity(0.05);
    assert!((vx - 1000.0).abs() < 1.0);
    assert!((vy + 500.0).abs() < 1.0);
    // Resting past STOP_THRESHOLD cancels velocity.
    assert_eq!(tracker.velocity(0.20), (0.0, 0.0));
}
