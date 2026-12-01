//! Interactive gallery of the `cpui-motion` `presets` feature (137 `MotionPreset`s,
//! 24 `PresencePreset`s, interactive container presets, and procedural UI effects).
//!
//! Run with: `cargo run --release --features presets --example presets_gallery`

use cpui::{App, Appearance, Color, Options, Rect, Sizing, Ui};
use cpui_motion::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum View {
    MotionCatalog,
    PresenceCatalog,
    EffectsAndContainers,
}

struct PresetsGallery {
    view: View,
    dark: bool,
    slow_mo: bool,
    kind_filter: MotionKind,
    selected_motion: MotionPreset,
    play_trigger: u64,
    selected_presence: PresencePreset,
    presence_open: bool,
    presence_epoch: u64,
    counter_target: f32,
    typewriter_epoch: u64,
}

impl Default for PresetsGallery {
    fn default() -> Self {
        Self {
            view: View::MotionCatalog,
            dark: false,
            slow_mo: false,
            kind_filter: MotionKind::Enter,
            selected_motion: MotionPreset::BounceIn,
            play_trigger: 1,
            selected_presence: PresencePreset::Dialog,
            presence_open: true,
            presence_epoch: 0,
            counter_target: 12_480.0,
            typewriter_epoch: 0,
        }
    }
}

impl App for PresetsGallery {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let cfg = MotionConfig::new().time_scale(if self.slow_mo { 0.35 } else { 1.0 });
        ui.motion_config(cfg, |ui| {
            ui.column().fill().p(20).gap(16).children(|ui| {
                self.header(ui);
                self.nav(ui);
                ui.scroll().fill().children(|ui| match self.view {
                    View::MotionCatalog => self.motion_catalog(ui),
                    View::PresenceCatalog => self.presence_catalog(ui),
                    View::EffectsAndContainers => self.effects_view(ui),
                });
            });
        });
    }
}

impl PresetsGallery {
    fn header(&mut self, ui: &mut Ui<'_>) {
        ui.row().w_fill().gap(12).children(|ui| {
            ui.column().gap(2).children(|ui| {
                ui.title("cpui-motion presets gallery");
                ui.text(format_args!(
                    "{} MotionPresets · {} PresencePresets · procedural UI effects",
                    MotionPreset::ALL.len(),
                    PresencePreset::ALL.len()
                ))
                .muted();
            });
            ui.spacer();
            let _ = ui.switch(&mut self.slow_mo, "Slow-Mo");
            if ui.switch(&mut self.dark, "Dark").changed() {
                ui.set_appearance(if self.dark {
                    Appearance::Dark
                } else {
                    Appearance::Light
                });
            }
        });
    }

    fn nav(&mut self, ui: &mut Ui<'_>) {
        ui.row().gap(8).children(|ui| {
            for (v, label) in [
                (View::MotionCatalog, "137 MotionPresets"),
                (View::PresenceCatalog, "24 PresencePresets"),
                (View::EffectsAndContainers, "Effects & Containers"),
            ] {
                let active = self.view == v;
                let btn = ui.button(label);
                let resp = if active { btn.primary() } else { btn.outline() };
                if resp.clicked() {
                    self.view = v;
                }
            }
        });
    }

    fn motion_catalog(&mut self, ui: &mut Ui<'_>) {
        let t = ui.theme();
        ui.column().w_fill().gap(16).children(|ui| {
            // Stage preview.
            let fx = if self.selected_motion.kind() == MotionKind::Loop {
                ui.motion_preset(("loop", self.selected_motion), self.selected_motion)
            } else {
                ui.motion_trigger(
                    ("stage", self.selected_motion),
                    self.play_trigger,
                    self.selected_motion,
                )
            };

            ui.card().gap(12).children(|ui| {
                ui.row().w_fill().gap(10).children(|ui| {
                    ui.heading(self.selected_motion.name());
                    ui.text(format_args!(
                        "[{:?} · {}]",
                        self.selected_motion.kind(),
                        self.selected_motion.group().label()
                    ))
                    .muted();
                    ui.spacer();
                    if ui.button("Replay").primary().clicked() {
                        self.play_trigger += 1;
                    }
                    if let Some(pair) = self.selected_motion.reverse_pair()
                        && ui.button(format!("Pair: {}", pair.name())).outline().clicked()
                    {
                        self.selected_motion = pair;
                        self.kind_filter = pair.kind();
                        self.play_trigger += 1;
                    }
                });

                // Canvas stage rendering offset + scale + rotation + opacity faithfully.
                let accent = t.accent;
                let bg = t.muted;
                ui.canvas(Sizing::FILL, 140).paint(|p| {
                    let (w, h) = p.size();
                    p.rounded(Rect::new(0.0, 0.0, w, h), 10.0, bg);

                    let cx = w * 0.5 + fx.offset_x;
                    let cy = h * 0.5 + fx.offset_y;
                    let bw = (112.0 * fx.scale_x).max(4.0);
                    let bh = (52.0 * fx.scale_y).max(4.0);
                    let col = accent.alpha(fx.opacity.clamp(0.0, 1.0));
                    let rad = fx.rotation.to_radians();

                    if rad.abs() < 0.001 {
                        p.rounded(Rect::new(cx - bw * 0.5, cy - bh * 0.5, bw, bh), 10.0, col);
                    } else {
                        let hw = bw * 0.5;
                        let hh = bh * 0.5;
                        let (s, c) = rad.sin_cos();
                        let corners = [(-hw, -hh), (hw, -hh), (hw, hh), (-hw, hh)];
                        let pts: [(f32, f32); 4] =
                            corners.map(|(x, y)| (cx + x * c - y * s, cy + x * s + y * c));
                        for i in 0..4 {
                            p.line(pts[i], pts[(i + 1) % 4], 3.0, col);
                        }
                        p.circle((cx, cy), (bw.min(bh) * 0.25).max(3.0), 3.0, col);
                    }
                });

                ui.text(format_args!(
                    "offset=({:+.1}, {:+.1})  scale=({:.2}, {:.2})  rot={:+.1}°  opacity={:.2}",
                    fx.offset_x, fx.offset_y, fx.scale_x, fx.scale_y, fx.rotation, fx.opacity
                ))
                .muted();
            });

            // Kind filter tabs.
            ui.row().gap(8).children(|ui| {
                for (kind, label) in [
                    (MotionKind::Enter, "Enter"),
                    (MotionKind::Exit, "Exit"),
                    (MotionKind::Attention, "Attention"),
                    (MotionKind::Loop, "Loop"),
                ] {
                    let count = MotionPreset::ALL.iter().filter(|p| p.kind() == kind).count();
                    let btn = ui.button(format!("{label} ({count})"));
                    let resp = if self.kind_filter == kind {
                        btn.primary()
                    } else {
                        btn.outline()
                    };
                    if resp.clicked() {
                        self.kind_filter = kind;
                    }
                }
            });

            // Preset buttons arranged in rows of 5.
            let filtered: Vec<MotionPreset> = MotionPreset::ALL
                .iter()
                .copied()
                .filter(|p| p.kind() == self.kind_filter)
                .collect();
            ui.column().w_fill().gap(6).children(|ui| {
                for chunk in filtered.chunks(5) {
                    ui.row().gap(6).children(|ui| {
                        for &preset in chunk {
                            let btn = ui.button(preset.name()).small();
                            let resp = if self.selected_motion == preset {
                                btn.primary()
                            } else {
                                btn.outline()
                            };
                            if resp.clicked() {
                                self.selected_motion = preset;
                                self.play_trigger += 1;
                            }
                        }
                    });
                }
            });
        });
    }

    fn presence_catalog(&mut self, ui: &mut Ui<'_>) {
        let t = ui.theme();
        ui.column().w_fill().gap(16).children(|ui| {
            ui.card().gap(12).children(|ui| {
                ui.row().w_fill().gap(10).children(|ui| {
                    ui.heading(format!("PresencePreset::{}", self.selected_presence.name()));
                    ui.spacer();
                    if ui
                        .button(if self.presence_open { "Exit" } else { "Enter" })
                        .primary()
                        .clicked()
                    {
                        self.presence_open = !self.presence_open;
                    }
                });

                ui.row()
                    .w_fill()
                    .h(120)
                    .center()
                    .bg_muted()
                    .rounded_md()
                    .overflow_hidden()
                    .children(|ui| {
                        ui.presence_preset(
                            (
                                "presence-preview",
                                self.selected_presence,
                                self.presence_epoch,
                            ),
                            self.presence_open,
                            self.selected_presence,
                            |ui, p| {
                                let w = (220.0 * p.scale_x()).max(8.0);
                                let h = (64.0 * p.scale_y()).max(8.0);
                                ui.row()
                                    .size(w, h)
                                    .center()
                                    .bg(t.accent)
                                    .rounded_lg()
                                    .disabled(p.is_exiting())
                                    .opacity(p.opacity())
                                    .offset(p.offset_x(), p.offset_y())
                                    .children(|ui| {
                                        ui.text(format_args!("{:?}", p.phase))
                                            .text_color(Color::hex(0xffffff));
                                    });
                            },
                        );
                    });
            });

            ui.column().w_fill().gap(6).children(|ui| {
                for chunk in PresencePreset::ALL.chunks(6) {
                    ui.row().gap(6).children(|ui| {
                        for &preset in chunk {
                            let btn = ui.button(preset.name()).small();
                            let resp = if self.selected_presence == preset {
                                btn.primary()
                            } else {
                                btn.outline()
                            };
                            if resp.clicked() {
                                self.selected_presence = preset;
                                self.presence_open = true;
                                self.presence_epoch += 1;
                            }
                        }
                    });
                }
            });
        });
    }

    fn effects_view(&mut self, ui: &mut Ui<'_>) {
        let t = ui.theme();
        ui.column().w_fill().gap(16).children(|ui| {
            // Interactive MotionContainer presets.
            ui.card().gap(12).children(|ui| {
                ui.heading("Interactive MotionContainer Presets");
                ui.row().w_fill().gap(12).children(|ui| {
                    ui.motion_card("lift").w(180).preset_card_lift().children(|ui| {
                        ui.heading("Card Lift");
                        ui.text("Hover to lift & deepen shadow").muted();
                    });
                    ui.motion_row("tactile")
                        .size(160, 48)
                        .center()
                        .bg(t.accent)
                        .rounded(t.radius)
                        .preset_tactile_press()
                        .children(|ui| {
                            ui.text("Tactile Press").text_color(Color::hex(0xffffff));
                        });
                    ui.motion_row("nudge")
                        .size(170, 48)
                        .center()
                        .bg(t.muted)
                        .rounded(t.radius)
                        .preset_nudge_right(6.0)
                        .children(|ui| {
                            ui.text("Nudge Right ->");
                        });
                });
            });

            // Procedural UI effects.
            ui.card().gap(12).children(|ui| {
                ui.heading("Procedural UI Effects (Zero-Allocation)");

                // 1. Skeleton shimmer + pulse.
                let shimmer_t = ui.effect_shimmer("skel-shimmer");
                let skel_alpha = ui.effect_skeleton_pulse("skel-pulse");
                ui.row().gap(12).children(|ui| {
                    ui.row().size(180, 20).bg(t.muted).rounded_md().overflow_hidden().children(
                        |ui| {
                            ui.row()
                                .size(60, 20)
                                .offset(shimmer_t * 220.0 - 60.0, 0)
                                .bg(t.surface.alpha(0.75))
                                .children(|_| {});
                        },
                    );
                    ui.row()
                        .size(140, 20)
                        .bg(t.muted)
                        .opacity(skel_alpha)
                        .rounded_md()
                        .children(|_| {});
                });

                // 2. Typing dots + indeterminate progress bar + rainbow swatch + radar ping.
                let dots = ui.effect_typing_dots("chat-dots", 3);
                let (bar_start, bar_end) = ui.effect_indeterminate_bar("loading-bar");
                let rainbow = ui.effect_rainbow_oklab("rainbow", 4000.0, 0.68, 0.16);
                let (ring_scale, ring_alpha) = ui.effect_pulse_ring("radar");

                ui.row().gap(20).children(|ui| {
                    ui.row().p(8).gap(6).bg_muted().rounded_full().children(|ui| {
                        for dy in dots.iter().take(3) {
                            ui.row()
                                .size(8, 8)
                                .offset(0, *dy)
                                .bg(t.accent)
                                .rounded_full()
                                .children(|_| {});
                        }
                    });

                    ui.row().size(200, 8).bg_muted().rounded_full().overflow_hidden().children(
                        |ui| {
                            let w = ((bar_end - bar_start) * 200.0).max(8.0);
                            ui.row()
                                .size(w, 8)
                                .offset(bar_start * 200.0, 0)
                                .bg(t.accent)
                                .rounded_full()
                                .children(|_| {});
                        },
                    );

                    ui.row().size(28, 28).bg(rainbow).rounded_full().children(|_| {});

                    ui.canvas(36, 36).paint(|p| {
                        let r = 8.0 * ring_scale;
                        p.circle((18.0, 18.0), r, 2.0, t.accent.alpha(ring_alpha));
                        p.rounded(Rect::new(12.0, 12.0, 12.0, 12.0), 6.0, t.accent);
                    });

                    // Synchronized spinner.
                    let spin_deg = ui.effect_spinner_angle("spinner", 900.0);
                    ui.canvas(36, 36).paint(|p| {
                        let rad = spin_deg.to_radians();
                        let (s, c) = rad.sin_cos();
                        p.circle((18.0, 18.0), 12.0, 2.0, t.border);
                        p.line(
                            (18.0 + c * 4.0, 18.0 + s * 4.0),
                            (18.0 + c * 12.0, 18.0 + s * 12.0),
                            3.0,
                            t.accent,
                        );
                    });
                });

                // 3. Marquee ticker.
                let mq = ui.effect_marquee("ticker", 320.0, 64.0);
                ui.row()
                    .w(320)
                    .h(26)
                    .bg_muted()
                    .rounded_md()
                    .overflow_hidden()
                    .children(|ui| {
                        ui.row().offset(-mq, 3).gap(16).children(|ui| {
                            ui.text("cpui-motion · 137 MotionPresets · 24 PresencePresets · 0-alloc CPU physics");
                            ui.text("cpui-motion · 137 MotionPresets · 24 PresencePresets · 0-alloc CPU physics");
                        });
                    });

                // 4. Count-up & Typewriter.
                let shown_num = ui.effect_count_up("kpi", self.counter_target);
                let sample = "Zero-allocation CPU animations with cpui-motion presets!";
                let chars = ui.effect_typewriter(
                    ("tw", self.typewriter_epoch),
                    sample.chars().count(),
                    32.0,
                );
                let visible: String = sample.chars().take(chars).collect();
                ui.row().gap(12).children(|ui| {
                    ui.heading(format!("{shown_num:.0}"));
                    if ui.button("Random KPI").outline().small().clicked() {
                        self.counter_target = if self.counter_target > 20_000.0 {
                            4_250.0
                        } else {
                            38_920.0
                        };
                    }
                    if ui.button("Replay Typewriter").outline().small().clicked() {
                        self.typewriter_epoch += 1;
                    }
                });
                ui.text(&visible).muted();
            });
        });
    }
}

fn main() -> Result<(), cpui::Error> {
    cpui::run(
        Options::new("cpui-motion Presets Gallery").size(780, 660),
        PresetsGallery::default(),
    )
}
