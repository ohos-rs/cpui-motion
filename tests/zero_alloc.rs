//! Verifies CPUI's core performance invariant: ZERO heap allocations during both
//! settled idle frames AND active ticking animation frames.

#![allow(unsafe_code)] // Counting global allocator.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::time::{Duration, Instant};

use cpui::{App, Color, Context, Offscreen, Rect, Style, Theme, Ui};
use cpui_motion::prelude::*;

thread_local! {
    static COUNTING: Cell<bool> = const { Cell::new(false) };
    static ALLOCATIONS: Cell<usize> = const { Cell::new(0) };
}

struct Counting;

fn record_alloc() {
    let _ = COUNTING.try_with(|on| {
        if on.get() {
            ALLOCATIONS.with(|n| n.set(n.get() + 1));
            on.set(false);
            if std::env::var_os("CPUI_MOTION_ALLOC_TRACE").is_some() {
                let bt = std::backtrace::Backtrace::force_capture().to_string();
                let ours: Vec<&str> = bt.lines().filter(|l| l.contains("cpui")).take(8).collect();
                eprintln!("ALLOC\n{}", ours.join("\n"));
            }
            on.set(true);
        }
    });
}

// SAFETY: forwards directly to the system allocator while counting on the current thread.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        record_alloc();
        // SAFETY: upholds GlobalAlloc::alloc contract.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: `ptr` came from System.alloc with `layout`.
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        record_alloc();
        // SAFETY: upholds GlobalAlloc::realloc contract.
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

#[derive(Clone, Copy)]
struct Item {
    id: u32,
}

struct EverythingAnimated {
    open: bool,
    pulse: bool,
    items: Vec<Item>,
    mv: MotionValue<f32>,
}

impl App for EverythingAnimated {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let t = ui.theme();
        let (x, color) = ui.motion(
            "tuple",
            (
                if self.open { 180.0_f32 } else { 0.0 },
                OklabColor(if self.open { t.accent } else { t.muted }),
            ),
            Spring::snappy(),
        );
        let phase = ui.spring_phase("phase", self.open, Spring::bouncy());
        let tween_v = ui.tween(
            "tween",
            if self.open { 1.0_f32 } else { 0.0 },
            Tween::ms(300.0).ease(Easing::EASE_OUT_EXPO),
        );
        let kf_v = if self.pulse {
            ui.keyframes(
                "kf",
                Keyframes::from_values([0.4_f32, 1.0, 0.4]),
                KeyframeTiming::ms(1000.0).infinite(),
            )
        } else {
            1.0
        };
        #[cfg(feature = "presets")]
        let preset_fx = ui.motion_preset("enter", MotionPreset::FadeInUp);
        #[cfg(not(feature = "presets"))]
        let preset_fx = {
            let id = MotionTransform::IDENTITY;
            ui.motion_preset(
                "enter",
                MotionSpec::new(
                    Keyframes::from_values([id.with_opacity(0.0).with_offset(0.0, 20.0), id]),
                    KeyframeTiming::ms(400.0).ease(Easing::EASE_OUT_EXPO),
                ),
            )
        };
        let mv_val = self.mv.update(ui);

        #[cfg(feature = "presets")]
        let _preset_effects = if self.pulse {
            let s = ui.effect_shimmer("fx-shimmer");
            let sk = ui.effect_skeleton_pulse("fx-skel");
            let dots = ui.effect_typing_dots("fx-dots", 3);
            let ang = ui.effect_spinner_angle("fx-spin", 900.0);
            let ring = ui.effect_pulse_ring("fx-ring");
            let bar = ui.effect_indeterminate_bar("fx-bar");
            let rb = ui.effect_rainbow_oklab("fx-rainbow", 4000.0, 0.68, 0.16);
            let mq = ui.effect_marquee("fx-marquee", 200.0, 40.0);
            (s + sk + dots[0] + ang + ring.0 + bar.1 + mq, rb)
        } else {
            (0.0, Color::hex(0x000000).alpha(0.0))
        };
        #[cfg(feature = "presets")]
        let _counter = ui.effect_count_up("fx-counter", if self.open { 100.0 } else { 20.0 });
        #[cfg(feature = "presets")]
        let _typed = ui.effect_typewriter("fx-tw", 24, 60.0);

        ui.column().p(16).gap(8).children(|ui| {
            // Static text exercises the text pipeline without rasterizing new
            // subpixel glyph bins inside cpui-render's GlyphCache on every frame.
            ui.text("Motion Benchmark");

            ui.motion_row("hero")
                .transition(Spring::snappy())
                .size(100, 32)
                .offset(x + mv_val * 0.1, preset_fx.offset_y)
                .bg(color.into_color())
                .opacity(kf_v * preset_fx.opacity)
                .rounded(phase.interpolate_clamped(4.0_f32, 12.0))
                .children(|_| {});

            ui.presence(
                "banner",
                self.open,
                PresenceConfig::fade_slide_up(12.0, Spring::snappy()),
                |ui, p| {
                    ui.row()
                        .size(120, 24)
                        .opacity(p.opacity())
                        .offset(0, p.offset_y())
                        .bg(t.muted)
                        .p(6)
                        .children(|_| {});
                },
            );

            ui.presence_group(
                "list",
                &self.items,
                |it| it.id,
                PresenceConfig::fade(Tween::ms(200.0)).animate_on_mount(false),
                |ui, it, p| {
                    ui.flip("row", Spring::snappy())
                        .style(
                            Style::row()
                                .size(80.0 + it.id as f32 * 10.0, 20)
                                .bg(t.muted)
                                .opacity(p.opacity()),
                        )
                        .children(|_| {});
                },
            );

            ui.reveal("details", self.open, Spring::snappy()).fade(true).children(|ui| {
                ui.row().size(140, 28).bg(t.muted).children(|_| {});
            });

            let active_rect = Rect::new(if self.open { 100.0 } else { 10.0 }, 10.0, 60.0, 24.0);
            let _pill = ui.follow_rect("pill", Some(active_rect), Spring::snappy());

            let _drag = ui
                .draggable("drag", DragConfig::new().lock_x())
                .size(40, 24)
                .bg(Color::hex(0x2563eb).alpha(0.3 + 0.7 * tween_v))
                .children(|_| {});
        });
    }
}

#[test]
fn zero_allocations_in_both_active_and_settled_animation_frames() {
    let mut renderer = Offscreen::new(600.0, 400.0, 1.0).unwrap();
    let mut ctx = Context::new(Theme::light());
    let mut clock = Instant::now();
    let mut app = EverythingAnimated {
        open: true,
        pulse: true,
        items: vec![Item { id: 1 }, Item { id: 2 }],
        mv: MotionValue::new(0.0),
    };

    // Warmup mount & caches.
    for _ in 0..4 {
        ctx.input.time = Some(clock);
        ctx.frame(&mut renderer, &mut app);
        clock += Duration::from_millis(16);
    }

    // Sanity check that our counting allocator works.
    ALLOCATIONS.with(|n| n.set(0));
    COUNTING.with(|on| on.set(true));
    std::hint::black_box(Box::new(42_u64));
    COUNTING.with(|on| on.set(false));
    assert_eq!(ALLOCATIONS.with(Cell::get), 1);

    // 1. Trigger active ticking animations across EVERY primitive (springs, tweens,
    //    OklabColor, keyframes, presence, reveal, flip, follow_rect, motion_container, MotionValue).
    app.open = false;
    app.mv.spring_to(100.0, Spring::snappy());
    ctx.input.time = Some(clock);
    ctx.frame(&mut renderer, &mut app);
    clock += Duration::from_millis(16);

    ALLOCATIONS.with(|n| n.set(0));
    COUNTING.with(|on| on.set(true));
    let mut any_repaint = false;
    for _ in 0..16 {
        ctx.input.time = Some(clock);
        let out = ctx.frame(&mut renderer, &mut app);
        any_repaint |= out.repaint;
        clock += Duration::from_millis(16);
    }
    COUNTING.with(|on| on.set(false));
    let active_allocs = ALLOCATIONS.with(Cell::get);
    assert!(any_repaint, "animations should be actively ticking");
    assert_eq!(
        active_allocs, 0,
        "{active_allocs} heap allocations during 16 active animation frames"
    );

    // 2. Settle everything (stop infinite loop) and verify steady settled frames allocate 0 bytes.
    app.pulse = false;
    for _ in 0..120 {
        ctx.input.time = Some(clock);
        let out = ctx.frame(&mut renderer, &mut app);
        clock += Duration::from_millis(20);
        if !out.repaint {
            break;
        }
    }

    ALLOCATIONS.with(|n| n.set(0));
    COUNTING.with(|on| on.set(true));
    for _ in 0..16 {
        ctx.input.time = Some(clock);
        let out = ctx.frame(&mut renderer, &mut app);
        assert!(!out.repaint, "settled UI must stay idle");
        assert_eq!(out.damaged, 0.0, "settled UI must incur 0 damage");
        clock += Duration::from_millis(16);
    }
    COUNTING.with(|on| on.set(false));
    let settled_allocs = ALLOCATIONS.with(Cell::get);
    assert_eq!(
        settled_allocs, 0,
        "{settled_allocs} heap allocations during 16 settled idle frames"
    );
}
