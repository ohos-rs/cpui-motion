//! Verification suite for the optional `effects` Cargo feature:
//! 137 `Effect` animations, 24 `Presence` transitions, design-system spring/easing
//! tokens, choreography patterns, interactive container modifiers, and procedural UI effects.

#![cfg(feature = "effects")]

use std::collections::HashSet;
use std::time::{Duration, Instant};

use cpui::{App, Context, Offscreen, Theme, Ui};
use cpui_motion::effects::{self, choreography, easings, springs};
use cpui_motion::prelude::*;

struct Driver {
    renderer: Offscreen,
    ctx: Context,
    clock: Instant,
}

impl Driver {
    fn new(theme: Theme) -> Self {
        let renderer = Offscreen::new(640.0, 480.0, 1.0).unwrap();
        let ctx = Context::new(theme);
        let clock = Instant::now();
        Self {
            renderer,
            ctx,
            clock,
        }
    }

    fn frame<A: App>(&mut self, app: &mut A) -> cpui::FrameOutput {
        self.ctx.input.time = Some(self.clock);
        self.ctx.frame(&mut self.renderer, app)
    }

    fn advance_ms<A: App>(&mut self, app: &mut A, ms: u64) -> cpui::FrameOutput {
        self.clock += Duration::from_millis(ms);
        self.frame(app)
    }
}

#[test]
fn catalog_counts_names_groups_pairs_and_overrides() {
    assert!(
        Effect::ALL.len() >= 120,
        "expected >= 120 Effects, got {}",
        Effect::ALL.len()
    );
    assert!(
        Presence::ALL.len() >= 20,
        "expected >= 20 Presence transitions, got {}",
        Presence::ALL.len()
    );

    let mut names = HashSet::new();
    for &e in Effect::ALL {
        assert!(
            names.insert(e.name()),
            "duplicate Effect name: {}",
            e.name()
        );
        assert_eq!(Effect::from_name(e.name()), Some(e));
        assert_eq!(Effect::from_name(&e.name().to_ascii_uppercase()), Some(e));

        let custom = e.duration_ms(777.0).delay_ms(55.0).with_spring(Spring::gentle());
        assert_eq!(custom.timing.duration, Duration::from_millis(777));
        assert_eq!(custom.timing.delay, Duration::from_millis(55));
        assert_eq!(custom.spring, Some(Spring::gentle()));

        if let Some(pair) = e.reverse_pair() {
            match e.kind() {
                MotionKind::Enter => assert_eq!(pair.kind(), MotionKind::Exit),
                MotionKind::Exit => assert_eq!(pair.kind(), MotionKind::Enter),
                other => panic!(
                    "non-enter/exit effect {:?} has reverse pair {:?}",
                    other, pair
                ),
            }
        }
    }

    for &g in EffectGroup::ALL {
        assert!(
            Effect::ALL.iter().any(|e| e.group() == g),
            "EffectGroup::{g:?} has no effects"
        );
    }

    let mut pnames = HashSet::new();
    for &tr in Presence::ALL {
        assert!(
            pnames.insert(tr.name()),
            "duplicate Presence name: {}",
            tr.name()
        );
        let cfg = tr.config();
        assert_eq!(cfg.present_value, MotionTransform::IDENTITY);
        assert_ne!(
            cfg.enter_from,
            MotionTransform::IDENTITY,
            "Presence::{} should animate from non-identity",
            tr.name()
        );
        assert_ne!(
            cfg.exit_to,
            MotionTransform::IDENTITY,
            "Presence::{} should exit to non-identity",
            tr.name()
        );
    }
}

#[test]
fn design_system_springs_easings_and_choreography_are_valid() {
    let all_springs = [
        springs::swiftui_default(),
        springs::swiftui_smooth(),
        springs::swiftui_snappy(),
        springs::swiftui_bouncy(),
        springs::ios_sheet(),
        springs::ios_scroll_bounce(),
        springs::macos_dock(),
        springs::m3_fast_spatial(),
        springs::m3_default_spatial(),
        springs::m3_slow_spatial(),
        springs::m3_fast_effects(),
        springs::m3_default_effects(),
        springs::m3_slow_effects(),
        springs::button_tap(),
        springs::toggle_thumb(),
        springs::magnetic_card(),
        springs::celebratory(),
    ];
    for s in all_springs {
        assert!(s.stiffness.is_finite() && s.stiffness > 0.0);
        assert!(s.damping.is_finite() && s.damping > 0.0);
        assert!(s.mass.is_finite() && s.mass > 0.0);
        let settle = s.settle_time(
            cpui_motion::SpringState {
                position: 0.0,
                velocity: 0.0,
            },
            100.0,
            0.01,
        );
        assert!(settle > Duration::ZERO && settle < Duration::from_secs(10));
    }

    let all_easings = [
        easings::M3_STANDARD,
        easings::M3_STANDARD_DECELERATE,
        easings::M3_STANDARD_ACCELERATE,
        easings::M3_EMPHASIZED_DECELERATE,
        easings::M3_EMPHASIZED_ACCELERATE,
        easings::FLUENT_FAST_INVOKE,
        easings::FLUENT_DECELERATE_MAX,
        easings::FLUENT_ACCELERATE_MAX,
        easings::FLUENT_EASY_EASE,
        easings::APPLE_EASE_IN_OUT,
        easings::TAILWIND_OUT,
        easings::TAILWIND_IN_OUT,
        easings::SNAPPY,
        easings::OVERSHOOT,
        easings::ANTICIPATION,
        easings::SILK_OUT,
    ];
    for e in all_easings {
        assert!((e.eval(0.0)).abs() < 1e-4);
        assert!((e.eval(1.0) - 1.0).abs() < 1e-4);
        assert!(e.eval(0.5).is_finite());
    }

    let list = choreography::list_cascade();
    assert_eq!(list.child_delay(0, 20), Duration::from_millis(30));
    assert!(list.child_delay(19, 20) <= Duration::from_millis(350));

    let ripple = choreography::grid_center_ripple();
    assert!(ripple.child_delay(4, 9) < ripple.child_delay(0, 9));

    let from_idx = choreography::grid_ripple_from(2);
    assert_eq!(from_idx.child_delay(2, 6), Duration::ZERO);
    assert!(from_idx.child_delay(5, 6) > from_idx.child_delay(3, 6));

    let _ = choreography::menu_cascade();
    let _ = choreography::hero_entrance();
    let _ = choreography::exit_reverse();
    let _ = choreography::modal_sequence();
}

#[test]
fn unified_presence_container_modifiers_and_procedural_effects_work_end_to_end() {
    struct EffectsApp {
        open: bool,
        target_num: f32,
        last_phase: Option<PresencePhase>,
        shimmer: f32,
        dots: [f32; effects::MAX_TYPING_DOTS],
        ring: (f32, f32),
        bar: (f32, f32),
        counter: f32,
        typed: usize,
        marquee: f32,
    }

    impl App for EffectsApp {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            self.last_phase = None;
            // Unified `ui.presence` accepts `Presence::Dialog` directly!
            ui.presence("dlg", self.open, Presence::Dialog, |ui, p| {
                self.last_phase = Some(p.phase);
                ui.motion_card("card")
                    .hover_lift()
                    .enter(Effect::FadeInUp)
                    .opacity(p.opacity())
                    .offset(p.offset_x(), p.offset_y())
                    .children(|_| {});
            });

            self.shimmer = ui.shimmer("sh");
            self.dots = ui.typing_dots("dots", 3);
            self.ring = ui.pulse_ring("ring");
            self.bar = ui.indeterminate_bar("bar");
            self.counter = ui.count_up("cnt", self.target_num);
            self.typed = ui.typewriter("tw", 10, 50.0);
            self.marquee = ui.marquee("mq", 200.0, 100.0);
            let _ = ui.skeleton_pulse("sk");
            let _ = ui.spinner_angle("sp", 800.0);
            let _ = ui.rainbow_oklab("rb", 4000.0, 0.7, 0.15);
        }
    }

    let mut d = Driver::new(Theme::light());
    let mut app = EffectsApp {
        open: true,
        target_num: 100.0,
        last_phase: None,
        shimmer: 0.0,
        dots: [0.0; effects::MAX_TYPING_DOTS],
        ring: (0.0, 0.0),
        bar: (0.0, 0.0),
        counter: 0.0,
        typed: 0,
        marquee: 0.0,
    };

    d.frame(&mut app);
    assert_eq!(app.last_phase, Some(PresencePhase::Entering));
    assert_eq!(app.typed, 0);

    d.advance_ms(&mut app, 100);
    assert!(app.typed > 0 && app.typed < 10, "typed={}", app.typed);
    assert!(app.counter > 0.0 && app.counter < 100.0);
    assert!(app.bar.1 >= app.bar.0);
    assert!(app.ring.0 >= 1.0 && app.ring.1 >= 0.0);
    assert!(app.marquee > 0.0);

    d.advance_ms(&mut app, 700);
    assert_eq!(app.typed, 10);
    assert!((app.counter - 100.0).abs() < 1e-3);

    app.open = false;
    d.advance_ms(&mut app, 20);
    assert_eq!(app.last_phase, Some(PresencePhase::Exiting));
    d.advance_ms(&mut app, 300);
    assert_eq!(app.last_phase, None);
}

#[test]
fn procedural_effects_respect_reduced_motion_and_stay_idle() {
    struct ReducedFxApp {
        typed: usize,
        counter: f32,
        dots: [f32; effects::MAX_TYPING_DOTS],
        marquee: f32,
    }

    impl App for ReducedFxApp {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            let _ = ui.shimmer("sh");
            let _ = ui.skeleton_pulse("sk");
            self.dots = ui.typing_dots("dots", 3);
            let _ = ui.spinner_angle("sp", 900.0);
            let _ = ui.pulse_ring("ring");
            let _ = ui.indeterminate_bar("bar");
            self.counter = ui.count_up("cnt", 500.0);
            self.typed = ui.typewriter("tw", 42, 30.0);
            let _ = ui.rainbow_oklab("rb", 4000.0, 0.7, 0.15);
            self.marquee = ui.marquee("mq", 300.0, 80.0);
        }
    }

    let mut theme = Theme::light();
    theme.motion = 0.0;
    let mut d = Driver::new(theme);
    let mut app = ReducedFxApp {
        typed: 0,
        counter: 0.0,
        dots: [1.0; effects::MAX_TYPING_DOTS],
        marquee: 99.0,
    };

    let out = d.frame(&mut app);
    assert!(
        !out.repaint,
        "reduced motion effects must not request repaints"
    );
    assert_eq!(app.typed, 42);
    assert_eq!(app.counter, 500.0);
    assert_eq!(app.dots, [0.0; effects::MAX_TYPING_DOTS]);
    assert_eq!(app.marquee, 0.0);
}
