//! Interactive showcase of `cpui-motion` features running on CPUI.
//!
//! Run with: `cargo run --release --example showcase`

use std::time::Duration;

use cpui::{App, Appearance, Color, Options, Sizing, Ui};
use cpui_motion::prelude::*;
use cpui_motion::sample_spring;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tab {
    Springs,
    Presence,
    Layout,
    Gestures,
}

#[derive(Clone)]
struct ToastItem {
    id: u32,
    title: String,
    accent: Color,
}

struct Showcase {
    tab: Tab,
    dark: bool,
    slow_mo: bool,
    reduce_motion: bool,
    // Tab 1: Springs
    toggled: bool,
    // Tab 2: Presence & Presets
    show_card: bool,
    shake_count: u64,
    jump_count: u64,
    next_id: u32,
    items: Vec<ToastItem>,
    // Tab 3: Layout
    grid_order: [u32; 6],
    reveal_open: bool,
    // Tab 4: Gestures
    active_pill: usize,
}

impl Default for Showcase {
    fn default() -> Self {
        Self {
            tab: Tab::Springs,
            dark: false,
            slow_mo: false,
            reduce_motion: false,
            toggled: false,
            show_card: true,
            shake_count: 0,
            jump_count: 0,
            next_id: 4,
            items: vec![
                ToastItem {
                    id: 1,
                    title: "Build succeeded".into(),
                    accent: Color::hex(0x16a34a),
                },
                ToastItem {
                    id: 2,
                    title: "Zero allocations verified".into(),
                    accent: Color::hex(0x2563eb),
                },
                ToastItem {
                    id: 3,
                    title: "Closed-form springs ready".into(),
                    accent: Color::hex(0x7c5cff),
                },
            ],
            grid_order: [1, 2, 3, 4, 5, 6],
            reveal_open: true,
            active_pill: 0,
        }
    }
}

impl App for Showcase {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let config = MotionConfig::new()
            .time_scale(if self.slow_mo { 0.25 } else { 1.0 })
            .reduced_motion(if self.reduce_motion {
                ReducedMotion::Always
            } else {
                ReducedMotion::FollowTheme
            });

        ui.motion_config(config, |ui| {
            ui.column().fill().p(20).gap(16).children(|ui| {
                self.header(ui);
                self.tab_bar(ui);
                ui.scroll().fill().children(|ui| match self.tab {
                    Tab::Springs => self.springs_tab(ui),
                    Tab::Presence => self.presence_tab(ui),
                    Tab::Layout => self.layout_tab(ui),
                    Tab::Gestures => self.gestures_tab(ui),
                });
            });
        });
    }
}

impl Showcase {
    fn header(&mut self, ui: &mut Ui<'_>) {
        ui.row().w_fill().gap(12).children(|ui| {
            ui.column().gap(2).children(|ui| {
                ui.title("cpui-motion");
                ui.text("State-driven, velocity-preserving, zero-allocation motion for CPUI")
                    .muted();
            });
            ui.spacer();
            let _ = ui.switch(&mut self.slow_mo, "0.25× Slow-Mo");
            let _ = ui.switch(&mut self.reduce_motion, "Reduce Motion");
            if ui.switch(&mut self.dark, "Dark").changed() {
                ui.set_appearance(if self.dark {
                    Appearance::Dark
                } else {
                    Appearance::Light
                });
            }
        });
    }

    fn tab_bar(&mut self, ui: &mut Ui<'_>) {
        let tabs = [
            (Tab::Springs, "Springs & Colors"),
            (Tab::Presence, "Presence & Presets"),
            (Tab::Layout, "FLIP & Reveal"),
            (Tab::Gestures, "Drag & Inertia"),
        ];
        ui.tabs(&mut self.tab, &tabs);
    }

    fn springs_tab(&mut self, ui: &mut Ui<'_>) {
        let t = ui.theme();
        ui.column().w_fill().gap(14).children(|ui| {
            ui.row().gap(10).children(|ui| {
                if ui
                    .button(if self.toggled {
                        "Retarget Left"
                    } else {
                        "Retarget Right"
                    })
                    .primary()
                    .clicked()
                {
                    self.toggled = !self.toggled;
                }
                ui.text("Click rapidly mid-flight to see velocity-preserving retargeting")
                    .muted();
            });

            let presets = [
                ("Snappy", Spring::snappy(), Color::hex(0x2563eb)),
                ("Bouncy", Spring::bouncy(), Color::hex(0x7c5cff)),
                ("Wobbly", Spring::wobbly(), Color::hex(0xd97706)),
                ("Smooth (Critical)", Spring::smooth(), Color::hex(0x16a34a)),
                (
                    "Molasses (Overdamped)",
                    Spring::molasses(),
                    Color::hex(0xdc2626),
                ),
            ];

            for (label, spring, color) in presets {
                ui.key(label, |ui| {
                    let target_x = if self.toggled { 280.0_f32 } else { 0.0 };
                    let target_color = OklabColor(if self.toggled { color } else { t.secondary });
                    let (x, ok_c) = ui.spring("track", (target_x, target_color), spring);
                    ui.card().gap(8).children(|ui| {
                        ui.row().w_fill().children(|ui| {
                            ui.text(label).font_medium();
                            ui.spacer();
                            ui.text(format_args!(
                                "k={:.0}, c={:.0}, x={x:.1}",
                                spring.stiffness, spring.damping
                            ))
                            .text_sm()
                            .muted();
                        });
                        ui.row().w(360).h(34).p(3).bg_muted().rounded_md().children(|ui| {
                            ui.row()
                                .size(74, 28)
                                .offset(x, 0)
                                .bg(ok_c.into_color())
                                .rounded_sm()
                                .center()
                                .children(|ui| {
                                    ui.text("Go").text_sm().text_color(if self.toggled {
                                        Color::hex(0xffffff)
                                    } else {
                                        t.foreground
                                    });
                                });
                        });
                    });
                });
            }

            // Live sampled spring curve visualization.
            let samples = sample_spring(0.0, 1.0, Spring::wobbly(), 60.0);
            ui.card().gap(8).children(|ui| {
                ui.text("Sampled Wobbly Spring Curve (exact closed-form output)").font_medium();
                ui.canvas(Sizing::FILL, 72).paint(|p| {
                    let (w, h) = p.size();
                    let accent = p.theme().accent;
                    let border = p.theme().border;
                    let target_y = h * 0.3;
                    p.line((0.0, target_y), (w, target_y), 1.0, border);
                    let denom = (samples.len().saturating_sub(1)).max(1) as f32;
                    for (i, pair) in samples.windows(2).enumerate() {
                        let x0 = (i as f32 / denom) * w;
                        let x1 = ((i + 1) as f32 / denom) * w;
                        let y0 = h * 0.9 - pair[0] * (h * 0.6);
                        let y1 = h * 0.9 - pair[1] * (h * 0.6);
                        p.line((x0, y0), (x1, y1), 2.0, accent);
                    }
                });
            });
        });
    }

    fn presence_tab(&mut self, ui: &mut Ui<'_>) {
        let t = ui.theme();
        ui.column().w_fill().gap(14).children(|ui| {
            ui.row().gap(8).children(|ui| {
                if ui
                    .button(if self.show_card {
                        "Hide Card"
                    } else {
                        "Show Card"
                    })
                    .primary()
                    .clicked()
                {
                    self.show_card = !self.show_card;
                }
                if ui.button("Shake!").outline().clicked() {
                    self.shake_count += 1;
                }
                if ui.button("Jump!").outline().clicked() {
                    self.jump_count += 1;
                }
                if ui.button("Add Notification").outline().clicked() {
                    let id = self.next_id;
                    self.next_id += 1;
                    self.items.insert(
                        0,
                        ToastItem {
                            id,
                            title: format!("Notification #{id}"),
                            accent: t.accent,
                        },
                    );
                }
            });

            #[cfg(feature = "presets")]
            let (shake, jump, float) = (
                ui.motion_trigger("shake", self.shake_count, MotionPreset::Shake),
                ui.motion_trigger("jump", self.jump_count, MotionPreset::Jump),
                ui.motion_preset("float", MotionPreset::Float),
            );
            #[cfg(not(feature = "presets"))]
            let (shake, jump, float) = {
                let id = MotionTransform::IDENTITY;
                let shake_spec = MotionSpec::new(
                    Keyframes::from_values([
                        id,
                        id.with_offset(-10.0, 0.0),
                        id.with_offset(10.0, 0.0),
                        id.with_offset(-6.0, 0.0),
                        id.with_offset(6.0, 0.0),
                        id,
                    ]),
                    KeyframeTiming::ms(420.0).ease(Easing::EaseInOut),
                );
                let jump_spec = MotionSpec::new(
                    Keyframes::from_values([id, id.with_offset(0.0, -18.0), id]),
                    KeyframeTiming::ms(520.0).ease(Easing::EaseInOut),
                );
                let float_spec = MotionSpec::new(
                    Keyframes::from_values([id, id.with_offset(0.0, -8.0), id]),
                    KeyframeTiming::ms(1600.0).ease(Easing::EASE_IN_OUT_SINE).infinite(),
                );
                (
                    ui.motion_trigger("shake", self.shake_count, shake_spec),
                    ui.motion_trigger("jump", self.jump_count, jump_spec),
                    ui.motion_preset("float", float_spec),
                )
            };

            ui.presence(
                "hero-presence",
                self.show_card,
                PresenceConfig::fade_slide_up(24.0, Spring::snappy()),
                |ui, p| {
                    ui.card()
                        .disabled(p.is_exiting())
                        .opacity(p.opacity())
                        .offset(
                            p.offset_x() + shake.offset_x,
                            p.offset_y() + jump.offset_y + float.offset_y * 0.3,
                        )
                        .children(|ui| {
                            ui.heading("Presence Card (Enter / Exit / Revive)");
                            ui.text(format_args!("Phase: {:?}", p.phase)).muted();
                        });
                },
            );

            ui.heading("PresenceGroup (Keyed List Enter & Exit)");
            let mut remove_id = None;
            ui.column().w_fill().gap(8).children(|ui| {
                ui.presence_group(
                    "notifs",
                    &self.items,
                    |n| n.id,
                    PresenceConfig::fade_slide_left(32.0, Spring::snappy()),
                    |ui, item, p| {
                        ui.row()
                            .w_fill()
                            .p(10)
                            .gap(10)
                            .bg_surface()
                            .bordered()
                            .rounded_md()
                            .disabled(p.is_exiting())
                            .opacity(p.opacity())
                            .offset(p.offset_x(), 0)
                            .children(|ui| {
                                ui.row()
                                    .size(8, 20)
                                    .bg(item.accent)
                                    .rounded_full()
                                    .children(|_| {});
                                ui.text(&item.title);
                                ui.spacer();
                                if ui.button("Dismiss").ghost().small().clicked() {
                                    remove_id = Some(item.id);
                                }
                            });
                    },
                );
            });
            if let Some(id) = remove_id {
                self.items.retain(|it| it.id != id);
            }
        });
    }

    fn layout_tab(&mut self, ui: &mut Ui<'_>) {
        let t = ui.theme();
        ui.column().w_fill().gap(16).children(|ui| {
            // Shared-element sliding pill (`follow_rect`).
            ui.card().gap(10).children(|ui| {
                ui.heading("Shared Layout Pill (follow_rect)");
                let labels = ["Overview", "Physics", "Benchmarks", "Settings"];
                let last_bar = ui.local("pill-bar-origin", || (0.0_f32, 0.0_f32));
                let last_target = ui.local("pill-target-rect", || None::<cpui::Rect>);
                let pill = ui.follow_rect("pill-bar", last_target, Spring::snappy());
                let mut active_rect = None;
                let (_, bar_resp) =
                    ui.stack().p(4).bg_muted().rounded_md().children_with_response(|ui| {
                        if let Some(r) = pill {
                            ui.row()
                                .size(r.w, r.h)
                                .offset(r.x - last_bar.0 - 4.0, r.y - last_bar.1 - 4.0)
                                .bg_surface()
                                .rounded_sm()
                                .shadow_sm()
                                .children(|_| {});
                        }
                        ui.row().gap(4).children(|ui| {
                            for (i, label) in labels.iter().enumerate() {
                                let resp = ui.button(*label).ghost().small().response();
                                if resp.clicked() {
                                    self.active_pill = i;
                                }
                                if i == self.active_pill {
                                    active_rect = Some(resp.rect());
                                }
                            }
                        });
                    });
                ui.local_mut(
                    "pill-bar-origin",
                    || (0.0_f32, 0.0_f32),
                    |o| *o = (bar_resp.rect().x, bar_resp.rect().y),
                );
                ui.local_mut(
                    "pill-target-rect",
                    || None::<cpui::Rect>,
                    |r| *r = active_rect,
                );
            });

            // FLIP reorder grid.
            ui.card().gap(10).children(|ui| {
                ui.row().w_fill().children(|ui| {
                    ui.heading("FLIP Layout Reorder");
                    ui.spacer();
                    if ui.button("Rotate").outline().clicked() {
                        self.grid_order.rotate_left(1);
                    }
                    if ui.button("Reverse").outline().clicked() {
                        self.grid_order.reverse();
                    }
                });
                ui.grid_cols(3).gap(10).children(|ui| {
                    for id in self.grid_order {
                        let hue = match id {
                            1 => 0x2563eb,
                            2 => 0x7c5cff,
                            3 => 0x16a34a,
                            4 => 0xd97706,
                            5 => 0xdc2626,
                            _ => 0x0891b2,
                        };
                        ui.key(id, |ui| {
                            ui.flip("tile", Spring::bouncy())
                                .h(60)
                                .w_fill()
                                .bg(Color::hex(hue))
                                .rounded(t.radius)
                                .p(12)
                                .children(|ui| {
                                    ui.text(format_args!("Tile #{id}"))
                                        .font_bold()
                                        .text_color(Color::hex(0xffffff));
                                });
                        });
                    }
                });
            });

            // Spring Reveal.
            ui.card().gap(8).children(|ui| {
                ui.row().w_fill().children(|ui| {
                    ui.heading("Spring Collapsible Reveal");
                    ui.spacer();
                    if ui
                        .button(if self.reveal_open {
                            "Collapse"
                        } else {
                            "Expand"
                        })
                        .outline()
                        .clicked()
                    {
                        self.reveal_open = !self.reveal_open;
                    }
                });
                ui.reveal("spring-reveal", self.reveal_open, Spring::snappy())
                    .fade(true)
                    .gap(6)
                    .p(8)
                    .children(|ui| {
                        ui.text("Velocity-preserving spring reveal with measured clipping.");
                        ui.text("Toggle mid-flight — it reverses smoothly with zero jump!").muted();
                    });
            });
        });
    }

    fn gestures_tab(&mut self, ui: &mut Ui<'_>) {
        let t = ui.theme();
        ui.column().w_fill().gap(16).children(|ui| {
            ui.card().gap(8).children(|ui| {
                ui.heading("Elastic Spring-Back Card");
                ui.text("Tracks the pointer 1:1 while held, then springs back preserving throw velocity.")
                    .muted();
                ui.row().w_fill().h(110).center().bg_muted().rounded_md().children(|ui| {
                    let (_, drag, _) = ui
                        .draggable(
                            "spring-card",
                            DragConfig::new()
                                .bounds_x(-140.0..=140.0)
                                .bounds_y(-30.0..=30.0)
                                .elastic(0.3)
                                .spring_back(Spring::bouncy()),
                        )
                        .size(140, 56)
                        .center()
                        .bg(t.accent)
                        .rounded(t.radius_lg)
                        .shadow(12, 4, t.shadow)
                        .children(|ui| {
                            ui.text("Drag & Throw")
                                .font_medium()
                                .text_color(t.accent_foreground);
                        });
                    let _ = drag;
                });
            });

            ui.card().gap(8).children(|ui| {
                ui.heading("Inertia & Bouncing Bounds + Snap Detents");
                ui.row().w_fill().h(72).p(12).bg_muted().rounded_md().children(|ui| {
                    let (_, state, _) = ui
                        .draggable(
                            "inertia-puck",
                            DragConfig::new()
                                .lock_x()
                                .bounds_x(0.0..=360.0)
                                .elastic(0.2)
                                .inertia(Inertia::new().bounds(0.0, 360.0).bounce(0.55)),
                        )
                        .size(84, 44)
                        .center()
                        .bg(Color::hex(0x7c5cff))
                        .rounded(22)
                        .children(|ui| {
                            ui.text("Fling Me")
                                .text_sm()
                                .text_color(Color::hex(0xffffff));
                        });
                    let _ = state;
                });
            });

            // Staggered variant showcase.
            ui.variants(
                self.toggled,
                Orchestration::new()
                    .when(When::Together)
                    .stagger_children(Duration::from_millis(45))
                    .stagger_from(StaggerFrom::Center),
                |ui, scope| {
                    ui.card().gap(8).children(|ui| {
                        ui.row().w_fill().children(|ui| {
                            ui.heading("Center-Out Staggered Variants");
                            ui.spacer();
                            if ui.button("Wave").primary().clicked() {
                                self.toggled = !self.toggled;
                            }
                        });
                        ui.row().gap(8).children(|ui| {
                            let count = 7;
                            for i in 0..count {
                                let target_y = if scope.variant() { -12.0_f32 } else { 0.0 };
                                let tr = scope.child_transition(i, count, Spring::bouncy());
                                let y = ui.motion(("bar", i), target_y, tr);
                                ui.row()
                                    .size(32, 32)
                                    .offset(0, y)
                                    .bg(t.accent)
                                    .rounded_md()
                                    .children(|_| {});
                            }
                        });
                    });
                },
            );
        });
    }
}

fn main() -> Result<(), cpui::Error> {
    cpui::run(
        Options::new("cpui-motion Showcase").size(760, 680),
        Showcase::default(),
    )
}
