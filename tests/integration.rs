//! End-to-end integration tests driving real CPUI `Offscreen` + `Context` frames.

use std::time::{Duration, Instant};

use cpui::{App, Color, Context, Offscreen, Rect, Theme, Ui};
use cpui_motion::prelude::*;

struct Driver<A: App> {
    target: Offscreen,
    ctx: Context,
    app: A,
    clock: Instant,
}

impl<A: App> Driver<A> {
    fn new(app: A, theme: Theme) -> Self {
        let mut ctx = Context::new(theme);
        let clock = Instant::now();
        ctx.input.time = Some(clock);
        let mut d = Self {
            target: Offscreen::new(600.0, 400.0, 1.0).unwrap(),
            ctx,
            app,
            clock,
        };
        d.frame();
        d
    }

    fn frame(&mut self) -> cpui::FrameOutput {
        self.ctx.input.time = Some(self.clock);
        self.ctx.frame(&mut self.target, &mut self.app)
    }

    fn advance(&mut self, dur: Duration) -> cpui::FrameOutput {
        self.clock += dur;
        self.frame()
    }

    fn click_rect(&mut self, rect: Rect) -> cpui::FrameOutput {
        let center = (rect.x + rect.w * 0.5, rect.y + rect.h * 0.5);
        self.ctx.input.pointer = Some(center);
        self.ctx.input.pressed = true;
        self.ctx.input.down = true;
        self.frame();
        self.ctx.input.released = true;
        self.ctx.input.down = false;
        self.frame()
    }
}

#[test]
fn spring_preserves_velocity_on_mid_flight_retarget_and_stops_repainting_when_idle() {
    struct Panel {
        target: f32,
        history: Vec<f32>,
    }

    impl App for Panel {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            let x = ui.spring("x", self.target, Spring::new(100.0, 2.0, 1.0));
            self.history.push(x);
            ui.row().size(40, 40).offset(x, 0).bg(Color::hex(0x2563eb)).children(|_| {});
        }
    }

    let mut d = Driver::new(
        Panel {
            target: 0.0,
            history: Vec::new(),
        },
        Theme::light(),
    );
    // Settled initially: no repaint, zero damage on subsequent idle frame.
    let idle = d.advance(Duration::from_secs(10));
    assert!(!idle.repaint);
    assert_eq!(idle.damaged, 0.0);

    // Trigger target change after a 10s idle pause: must start smoothly near 0, NOT jump to 100!
    d.app.target = 100.0;
    let start = d.frame();
    assert!(start.repaint, "must request repaint when target changes");
    assert_eq!(*d.app.history.last().unwrap(), 0.0);

    let mid = d.advance(Duration::from_millis(50));
    assert!(mid.repaint);
    let before_retarget = *d.app.history.last().unwrap();
    assert!(before_retarget > 0.0 && before_retarget < 100.0);

    // Flip target back to 0 mid-flight: positive momentum carries value further positive first!
    d.app.target = 0.0;
    d.frame();
    d.advance(Duration::from_millis(5));
    let after_retarget = *d.app.history.last().unwrap();
    assert!(
        after_retarget > before_retarget,
        "momentum must carry forward briefly on reversal: before={before_retarget}, after={after_retarget}"
    );

    // Let spring settle completely.
    for _ in 0..400 {
        let out = d.advance(Duration::from_millis(50));
        if !out.repaint {
            break;
        }
    }
    let settled_val = *d.app.history.last().unwrap();
    assert_eq!(settled_val, 0.0);
    let idle_after = d.advance(Duration::from_millis(16));
    assert!(!idle_after.repaint);
    assert_eq!(idle_after.damaged, 0.0);
}

#[test]
fn multipass_click_keeps_repaint_alive_and_does_not_double_step() {
    struct ToggleApp {
        open: bool,
        button_rect: Rect,
        value: f32,
        settled: bool,
        passes_this_frame: u32,
    }

    impl App for ToggleApp {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            self.passes_this_frame += 1;
            let btn = ui.button("Toggle").response();
            self.button_rect = btn.rect();
            if btn.clicked() {
                self.open = !self.open;
            }
            let target = if self.open { 200.0_f32 } else { 0.0 };
            let out =
                ui.motion_with("slide", target, Tween::ms(200.0).ease(Easing::Linear)).output();
            self.value = out.value;
            self.settled = out.settled;
            ui.row().size(20, 20).offset(self.value, 0).children(|_| {});
        }
    }

    let mut d = Driver::new(
        ToggleApp {
            open: false,
            button_rect: Rect::default(),
            value: 0.0,
            settled: true,
            passes_this_frame: 0,
        },
        Theme::light(),
    );

    d.app.passes_this_frame = 0;
    let click_out = d.click_rect(d.app.button_rect);
    assert!(d.app.open);
    assert!(
        d.app.passes_this_frame >= 2,
        "CPUI click should run multiple settlement passes"
    );
    assert!(
        click_out.repaint,
        "repaint must survive Context::resume() across multi-pass frame"
    );
    assert!(!d.app.settled);
    assert_eq!(d.app.value, 0.0, "starts cleanly at 0 on trigger frame");

    // Advance exactly half of 200 ms -> must be 100.0, not double-stepped to 200.0!
    let half = d.advance(Duration::from_millis(100));
    assert!(half.repaint);
    assert!(!d.app.settled);
    assert!((d.app.value - 100.0).abs() < 1.0, "val={}", d.app.value);

    // At 200 ms our tween has landed exactly on 200.0 and settled.
    d.advance(Duration::from_millis(100));
    assert_eq!(d.app.value, 200.0);
    assert!(d.app.settled);
    // Once CPUI's own button press-release fade settles too, the frame is completely idle.
    for _ in 0..5 {
        d.advance(Duration::from_millis(50));
    }
    let idle = d.advance(Duration::from_millis(50));
    assert!(!idle.repaint);
}

#[test]
fn reduced_motion_follows_theme_and_supports_override() {
    struct ReducedApp {
        open: bool,
        followed: f32,
        forced_play: f32,
    }

    impl App for ReducedApp {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            let target = if self.open { 100.0_f32 } else { 0.0 };
            self.followed = ui.spring("follow", target, Spring::snappy());
            self.forced_play = ui
                .motion_with("force", target, Spring::snappy())
                .reduced_motion(ReducedMotion::Never)
                .get();
        }
    }

    let mut theme = Theme::light();
    theme.motion = 0.0;
    let mut d = Driver::new(
        ReducedApp {
            open: false,
            followed: 0.0,
            forced_play: 0.0,
        },
        theme,
    );

    d.app.open = true;
    let out = d.advance(Duration::from_millis(16));
    // `followed` snaps immediately; `forced_play` starts animating.
    assert_eq!(d.app.followed, 100.0);
    assert_eq!(d.app.forced_play, 0.0);
    assert!(out.repaint);

    d.advance(Duration::from_millis(40));
    assert!(d.app.forced_play > 0.0 && d.app.forced_play < 100.0);
}

#[test]
fn max_fps_skips_intermediate_damage_redraws() {
    struct CappedApp {
        open: bool,
        val: f32,
    }

    impl App for CappedApp {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            let target = if self.open { 200.0_f32 } else { 0.0 };
            self.val = ui.tween(
                "capped",
                target,
                Tween::ms(500.0).ease(Easing::Linear).max_fps(10.0),
            );
            ui.row()
                .size(40, 40)
                .offset(self.val, 0)
                .bg(Color::hex(0x2563eb))
                .children(|_| {});
        }
    }

    let mut d = Driver::new(
        CappedApp {
            open: false,
            val: 0.0,
        },
        Theme::light(),
    );
    d.app.open = true;
    d.frame();
    // 10 fps = 100ms period. Advancing by 16ms keeps emitted value constant -> 0 pixel damage!
    let throttled = d.advance(Duration::from_millis(16));
    assert!(throttled.repaint);
    assert_eq!(d.app.val, 0.0);
    assert_eq!(throttled.damaged, 0.0);

    // Advancing past 100ms emits a new value and damages pixels.
    let emitted = d.advance(Duration::from_millis(90));
    assert!(d.app.val > 30.0);
    assert!(emitted.damaged > 0.0);

    // Final settle always snaps to exact target.
    let end = d.advance(Duration::from_millis(500));
    assert!(!end.repaint);
    assert_eq!(d.app.val, 200.0);
}

#[test]
fn presence_enters_exits_and_revives_mid_exit() {
    struct ModalApp {
        show: bool,
        rendered_phase: Option<PresencePhase>,
        rendered_opacity: f32,
    }

    impl App for ModalApp {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            self.rendered_phase = None;
            ui.presence(
                "modal",
                self.show,
                PresenceConfig::fade_slide_up(20.0, Tween::ms(200.0).ease(Easing::Linear)),
                |ui, p| {
                    self.rendered_phase = Some(p.phase);
                    self.rendered_opacity = p.opacity();
                    ui.card().opacity(p.opacity()).offset(0, p.offset_y()).children(|ui| {
                        ui.text("Modal");
                    });
                },
            );
        }
    }

    let mut d = Driver::new(
        ModalApp {
            show: false,
            rendered_phase: None,
            rendered_opacity: 0.0,
        },
        Theme::light(),
    );
    assert_eq!(d.app.rendered_phase, None);

    // Enter.
    d.app.show = true;
    let out = d.frame();
    assert!(out.repaint);
    assert_eq!(d.app.rendered_phase, Some(PresencePhase::Entering));
    assert_eq!(d.app.rendered_opacity, 0.0);

    d.advance(Duration::from_millis(250));
    assert_eq!(d.app.rendered_phase, Some(PresencePhase::Present));
    assert_eq!(d.app.rendered_opacity, 1.0);

    // Begin exit: stays mounted while opacity decreases.
    d.app.show = false;
    d.frame();
    assert_eq!(d.app.rendered_phase, Some(PresencePhase::Exiting));

    d.advance(Duration::from_millis(100));
    assert_eq!(d.app.rendered_phase, Some(PresencePhase::Exiting));
    assert!((d.app.rendered_opacity - 0.5).abs() < 0.05);

    // Revive mid-exit: continues upward from ~0.5 instead of resetting to 0!
    d.app.show = true;
    d.frame();
    assert_eq!(d.app.rendered_phase, Some(PresencePhase::Entering));
    assert!(d.app.rendered_opacity > 0.4);

    // Settle back to present, then exit to full unmount.
    d.advance(Duration::from_millis(250));
    assert_eq!(d.app.rendered_phase, Some(PresencePhase::Present));
    d.app.show = false;
    d.frame();
    d.advance(Duration::from_millis(250));
    assert_eq!(d.app.rendered_phase, None);
}

#[test]
fn presence_group_keeps_removed_items_mounted_during_exit() {
    #[derive(Clone)]
    struct Note {
        id: u32,
        text: String,
    }

    struct NotesApp {
        notes: Vec<Note>,
        rendered: Vec<(u32, PresencePhase)>,
    }

    impl App for NotesApp {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            self.rendered.clear();
            let config =
                PresenceConfig::fade(Tween::ms(200.0).ease(Easing::Linear)).animate_on_mount(false);
            ui.presence_group(
                "notes",
                &self.notes,
                |n| n.id,
                config,
                |ui, note, p| {
                    self.rendered.push((note.id, p.phase));
                    ui.row().opacity(p.opacity()).children(|ui| {
                        ui.text(&note.text);
                    });
                },
            );
        }
    }

    let mut d = Driver::new(
        NotesApp {
            notes: vec![
                Note {
                    id: 1,
                    text: "A".into(),
                },
                Note {
                    id: 2,
                    text: "B".into(),
                },
            ],
            rendered: Vec::new(),
        },
        Theme::light(),
    );
    assert_eq!(
        d.app.rendered,
        vec![(1, PresencePhase::Present), (2, PresencePhase::Present)]
    );

    // Remove item 1: stays mounted as Exiting!
    d.app.notes.remove(0);
    d.frame();
    d.advance(Duration::from_millis(100));
    assert_eq!(
        d.app.rendered,
        vec![(1, PresencePhase::Exiting), (2, PresencePhase::Present)]
    );

    // Finish exit: item 1 unmounts cleanly.
    d.advance(Duration::from_millis(150));
    assert_eq!(d.app.rendered, vec![(2, PresencePhase::Present)]);
}

#[test]
fn flip_reveal_and_follow_rect_animate_layout_changes() {
    struct LayoutApp {
        order: [u32; 2],
        active_tab: usize,
        open_reveal: bool,
        reveal_mounted: bool,
        indicator: Option<Rect>,
    }

    impl App for LayoutApp {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            // 1. FLIP list
            ui.column().gap(8).children(|ui| {
                for id in self.order {
                    ui.key(id, |ui| {
                        ui.flip("item", Spring::snappy()).h(30).w(100).children(|ui| {
                            ui.text(format_args!("Item {id}"));
                        });
                    });
                }
            });

            // 2. Shared-element follow_rect
            let mut active_rect = None;
            ui.row().gap(8).children(|ui| {
                for i in 0..2 {
                    let r = ui.button(format_args!("Tab {i}")).response().rect();
                    if i == self.active_tab {
                        active_rect = Some(r);
                    }
                }
            });
            self.indicator = ui.follow_rect("tab-pill", active_rect, Spring::snappy());

            // 3. Reveal
            self.reveal_mounted = ui
                .reveal("panel", self.open_reveal, Tween::ms(200.0))
                .fade(true)
                .children(|ui| {
                    ui.text("Hidden details");
                })
                .is_some();
        }
    }

    let mut d = Driver::new(
        LayoutApp {
            order: [1, 2],
            active_tab: 0,
            open_reveal: false,
            reveal_mounted: false,
            indicator: None,
        },
        Theme::light(),
    );
    d.frame();
    let initial_pill = d.app.indicator.expect("indicator should snap on first valid rect");
    assert!(!d.app.reveal_mounted);

    // Reorder FLIP items, switch tab, open reveal.
    d.app.order = [2, 1];
    d.app.active_tab = 1;
    d.app.open_reveal = true;
    let out = d.frame();
    assert!(out.repaint);
    assert!(d.app.reveal_mounted);

    d.advance(Duration::from_millis(50));
    let moving_pill = d.app.indicator.unwrap();
    assert!(
        moving_pill.x > initial_pill.x,
        "indicator should slide right"
    );

    // Collapse reveal: stays mounted while closing, unmounts once settled.
    d.advance(Duration::from_millis(400));
    d.app.open_reveal = false;
    d.frame();
    d.advance(Duration::from_millis(100));
    assert!(d.app.reveal_mounted);
    d.advance(Duration::from_millis(150));
    assert!(!d.app.reveal_mounted);
}

#[test]
fn draggable_follows_pointer_same_frame_and_snaps_with_velocity() {
    struct DragApp {
        rect: Rect,
        state: DragState,
    }

    impl App for DragApp {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            let cfg = DragConfig::new().snap_x(&[0.0, 200.0], Spring::snappy());
            let (_, state, resp) =
                ui.draggable("knob", cfg).size(60, 40).bg(Color::hex(0x2563eb)).children(|ui| {
                    ui.text("Drag");
                });
            self.state = state;
            self.rect = resp.rect();
        }
    }

    let mut d = Driver::new(
        DragApp {
            rect: Rect::default(),
            state: DragState::default(),
        },
        Theme::light(),
    );
    let cx = d.app.rect.x + d.app.rect.w * 0.5;
    let cy = d.app.rect.y + d.app.rect.h * 0.5;

    // Press at center.
    d.ctx.input.pointer = Some((cx, cy));
    d.ctx.input.pressed = true;
    d.ctx.input.down = true;
    d.frame();
    assert!(d.app.state.dragging);
    assert_eq!(d.app.state.x, 0.0);

    // Drag right by +80 px in 40 ms (velocity = +2000 px/s) -> follows pointer in the SAME frame!
    d.ctx.input.pointer = Some((cx + 80.0, cy));
    d.ctx.input.down = true;
    d.advance(Duration::from_millis(40));
    assert!(
        (d.app.state.x - 80.0).abs() < 0.5,
        "must follow pointer 1:1 on the same frame: {}",
        d.app.state.x
    );
    assert!(d.app.state.vx > 500.0);

    // Release: projected target > 200 so it springs to detent 200.0!
    d.ctx.input.released = true;
    d.ctx.input.down = false;
    let rel = d.advance(Duration::from_millis(10));
    assert!(rel.repaint);
    assert!(!d.app.state.dragging);
    assert!(d.app.state.settling);

    for _ in 0..120 {
        let out = d.advance(Duration::from_millis(16));
        if !out.repaint {
            break;
        }
    }
    assert!(
        (d.app.state.x - 200.0).abs() < 0.5,
        "should snap to 200.0 detent, got {}",
        d.app.state.x
    );
}

#[test]
fn motion_container_and_standalone_motion_value_work_end_to_end() {
    struct ContainerApp {
        accent: bool,
        mv: MotionValue<f32>,
    }

    impl App for ContainerApp {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            let v = self.mv.update(ui);
            let bg = if self.accent {
                Color::hex(0x2563eb)
            } else {
                Color::hex(0x18181b)
            };
            ui.motion_card("hero")
                .transition(Spring::snappy())
                .bg(bg)
                .offset(v, 0)
                .while_hover(|s| s.offset(v, -4))
                .children(|ui| {
                    ui.text("Animated card");
                });
        }
    }

    let mut d = Driver::new(
        ContainerApp {
            accent: false,
            mv: MotionValue::new(0.0),
        },
        Theme::light(),
    );
    d.app.accent = true;
    d.app.mv.spring_to(120.0, Spring::snappy());
    let out = d.frame();
    assert!(out.repaint);

    for _ in 0..120 {
        let o = d.advance(Duration::from_millis(16));
        if !o.repaint {
            break;
        }
    }
    assert!((d.app.mv.value() - 120.0).abs() < 0.1);
}

#[test]
fn motion_container_animates_per_corner_radius_and_margin_and_flip_preserves_margin() {
    struct Style02App {
        expanded: bool,
        flip_rect: Rect,
    }

    impl App for Style02App {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.column().fill().children(|ui| {
                let top_r = if self.expanded { 16.0 } else { 4.0 };
                let margin = if self.expanded { 12.0 } else { 2.0 };
                ui.motion_row("rounded-card")
                    .transition(Tween::ms(200.0))
                    .size(120, 48)
                    .rounded_t(top_r)
                    .m(margin)
                    .bg(Color::hex(0x2563eb))
                    .children(|_| {});

                let (_, resp) = ui
                    .flip("margined-flip", Spring::snappy())
                    .style(cpui::Style::row().size(80, 32).m(16).bg(Color::hex(0x10b981)))
                    .children_with_response(|_| {});
                self.flip_rect = resp.rect();
            });
        }
    }

    let mut d = Driver::new(
        Style02App {
            expanded: false,
            flip_rect: Rect::default(),
        },
        Theme::light(),
    );
    d.frame();
    // Flip outer anchor should honor the 16 px left margin rather than applying it to the inner box.
    let initial_y = d.app.flip_rect.y;
    assert!(
        (d.app.flip_rect.x - 16.0).abs() < 1.0,
        "FLIP outer anchor should start at x=16 due to margin, got {:?}",
        d.app.flip_rect
    );

    d.app.expanded = true;
    let out = d.frame();
    assert!(
        out.repaint,
        "per-corner radius & margin transition should animate"
    );

    for _ in 0..120 {
        let o = d.advance(Duration::from_millis(16));
        if !o.repaint {
            break;
        }
    }
    let settled = d.advance(Duration::from_millis(16));
    assert!(
        !settled.repaint,
        "per-corner radius & margin transition must settle cleanly"
    );
    assert!(
        (d.app.flip_rect.x - 16.0).abs() < 1.0,
        "FLIP outer anchor x must stay at 16, got {:?}",
        d.app.flip_rect
    );
    assert!(
        (d.app.flip_rect.y - (initial_y + 20.0)).abs() < 1.0,
        "expanded top+bottom margin (2->12 each) should shift sibling by +20 px: before={initial_y}, after={}",
        d.app.flip_rect.y
    );
}
