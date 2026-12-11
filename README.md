# cpui-motion

State-driven, velocity-preserving, zero-allocation animation library for **CPUI**.

Designed specifically around CPUI's immediate-mode CPU rendering architecture, combining:
- **GPUI**'s closed-form harmonic oscillator springs (`propagator`, `step_ramp`, `settle_time`, unbounded `Phase`)
- **`gpui-motion`**'s declarative state-driven target model, velocity-preserving retargeting, stack-packed `Animatable` channels (`MAX_CHANNELS = 8`), `Presence`, `Variants`, and FLIP layout animations
- **NSH**'s overflow-safe `f64` spring math, full CSS/RN easing & `steps()` curves, closed-form bounded bouncing `Inertia`, WAAPI `Keyframes`, `Effect` catalog, `DiffClamp`, and "pointer follows the hand" gesture discipline

## Architectural Alignment with CPUI

- **Zero per-frame heap allocations**: `Animatable` values pack into stack `[f32; 8]` channels, `Keyframes` store up to 8 stops inline, and animation state lives in CPUI's scoped `ui.local_mut` (automatically garbage-collected when unmounted). Verified with a `#[global_allocator]` test across both active ticking frames and settled frames.
- **Idle = 0 CPU / 0 redraws**: calls `ui.request_repaint()` only while active, snaps bit-exact to targets on settle so CPUI's damage hash reports `0.0` damage when idle, and supports `.max_fps(hz)` output quantization to skip unnecessary CPU rasterization.
- **Multi-pass frame safety**: uses `ui.elapsed()` (works in deterministic offscreen tests via `Input::time` and in WASM via `web-time`) so CPUI's 2–4 layout/input settlement passes within a single frame never double-step physics and never lose repaint requests across `Context::resume()`.
- **Reduced motion**: automatically respects `ui.theme().motion <= 0.0`, with subtree (`MotionConfig`) and per-animation (`ReducedMotion`) overrides.
- **Zero extra dependencies & zero `unsafe`**: depends only on `cpui` (`#![deny(unsafe_code)]`).

## Quick Example

Add `cpui` and `cpui-motion` to `Cargo.toml`:

```toml
[dependencies]
cpui = "0.2"
cpui-motion = "0.2.0"
```

> Note: `cpui 0.2` also exports its own `cpui::Easing` / `cpui::Motion`; import specific items from `cpui` (as below) rather than `use cpui::*` alongside `cpui_motion::prelude::*`.

```rust
use cpui::{App, Color, Options, Ui};
use cpui_motion::prelude::*;

#[derive(Default)]
struct Demo {
    open: bool,
}

impl App for Demo {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.column().p(24).gap(16).children(|ui| {
            if ui.button("Toggle").primary().clicked() {
                self.open = !self.open;
            }

            // State-driven, velocity-preserving multi-channel spring with perceptual Oklab color.
            let (x, color) = ui.spring(
                "panel",
                (
                    if self.open { 240.0_f32 } else { 0.0 },
                    OklabColor(if self.open {
                        Color::hex(0x2563eb)
                    } else {
                        Color::hex(0x27272a)
                    }),
                ),
                Spring::bouncy(),
            );
            ui.row()
                .size(80, 40)
                .offset(x, 0)
                .bg(color.into_color())
                .rounded(8)
                .children(|_| {});

            // Enter / Exit / Mid-exit revival.
            ui.presence(
                "card",
                self.open,
                PresenceConfig::fade_slide_up(20.0, Spring::snappy()),
                |ui, p| {
                    ui.card()
                        .disabled(p.is_exiting())
                        .opacity(p.opacity())
                        .offset(0, p.offset_y())
                        .children(|ui| {
                            ui.text("Smoothly enters and exits!");
                        });
                },
            );
        });
    }
}
```

## Capabilities

| Module | Highlights |
|---|---|
| `Animatable` | `f32`, `f64`, `Phase`, `Color`, `OklabColor`, `Corners`, `Edges`, `Rect`, `Shadow`, `MotionTransform`, `[f32; 1..=8]`, 2/3/4-tuples (compile-time checked `<= 8` channels) |
| `Spring` | Closed-form under/critical/overdamped (`f64` overflow-safe), `propagator`, `step_ramp`, `settle_time`, `from_response_damping`, `from_duration_bounce`, 8 presets |
| `Tween` & `Easing` | Data-driven `Copy` `Easing` (CSS `CubicBezier`, `Steps`, 11 analytic `Curve`s × `In/Out/InOut`, `Custom(fn)`), `Repeat`, `PlaybackDirection`, `Tween::theme` |
| `Inertia` | Closed-form exponential decay, bounded clamp & multi-bounce per frame, `bounce_spring`, `project_target`, `rest_time` |
| `Keyframes` & `MotionSpec` | Stack-backed 8-stop WAAPI keyframes, backwards fill, `repeat_synced`, custom `MotionSpec` with optional spring playback |
| `Presence` & `PresenceGroup` | Enter/exit/mid-exit velocity-preserving revival for single widgets and keyed lists |
| `Flip`, `follow_rect`, `Reveal` | FLIP layout reordering, shared-element rect follower (`layoutId`), spring/tween vertical & horizontal reveals |
| `Draggable` & `VelocityTracker` | Direct 1:1 pointer tracking while held, elastic rubber-band bounds, release handoff to `SpringTo`, `Inertia`, or `Snap` detents |
| `MotionContainer` | Physics-animated CPUI container with `.initial()`, `.while_hover()`, `.while_press()`, `.while_focus()` |
| `Variants` & `Stagger` | `StaggerFrom::{First, Last, Center, Index}`, capped list stagger, `When::{Together, BeforeChildren, AfterChildren}` |
| `MotionValue`, `DiffClamp`, `Sequence` | Standalone app-owned animated value, scroll-linked `DiffClamp` with settling, piecewise `interpolate_range` / `interpolate_oklab_colors`, stack-backed `Sequence` |

## Optional `effects` Feature (Off by Default)

To keep default builds minimal and aligned with CPUI's pay-only-for-what-you-use philosophy, the built-in animation catalog is disabled by default (`default = []`). Enable it in `Cargo.toml`:

```toml
[dependencies]
cpui-motion = { version = "0.2.0", features = ["effects"] }
```

Enabling `effects` unlocks:
- **137 `Effect` keyframe animations** (`Enter` 51 · `Exit` 43 · `Attention` 24 · `Loop` 19) across 11 `EffectGroup`s (`Fade`, `Slide`, `Zoom`, `Back`, `Bounce`, `Rotate`, `Special`, `Shake`, `Elastic`, `Emphasis`, `Ambient`) — played via `ui.play(key, Effect::BounceIn)` and `ui.play_on(key, trigger, Effect::Shake)`, with `.reverse_pair()`, `.from_name()`, `.duration_ms()`, `.delay_ms()`, and `.with_spring()`.
- **24 `Presence` component transitions**: `Dialog`, `Modal`, `Popover`, `Dropdown`, `Tooltip`, `Toast{Top,Bottom,Left,Right}`, `Drawer{Left,Right}`, `BottomSheet`, `TopSheet`, `Banner`, `MenuItem`, `ListItem`, `Badge`, `Backdrop`, `Page{Push,Pop,Crossfade}`, `TabSlide{Left,Right}`, `ZoomCard` — passed directly to the unified `ui.presence(...)` and `ui.presence_group(...)`.
- **Interactive `MotionContainer` modifiers**: `.enter(...)`, `.hover_lift()`, `.tactile()`, `.nudge_{right,left,up}()`, `.hover_highlight()`.
- **Design-system tokens**: `effects::springs::*` & `effects::easings::*` (`SwiftUI`/Apple HIG, Material Design 3, Fluent UI, Tailwind).
- **Choreography patterns**: `effects::choreography::{list_cascade, menu_cascade, hero_entrance, grid_center_ripple, grid_ripple_from, exit_reverse, modal_sequence}`.
- **Procedural UI animations** (zero-allocation, available directly on `Ui` or `cpui_motion::effects::*`): `ui.shimmer`, `ui.skeleton_pulse`, `ui.typing_dots`, `ui.spinner_angle`, `ui.pulse_ring`, `ui.indeterminate_bar`, `ui.count_up`, `ui.typewriter`, `ui.rainbow_oklab`, `ui.marquee`.

## Running Tests & Showcase

```bash
# Default (minimal core, effects disabled)
cargo test
cargo clippy --all-targets
cargo run --release --example showcase

# With optional effects catalog enabled
cargo test --features effects
cargo clippy --all-targets --features effects
cargo run --release --features effects --example gallery
```

## License

Licensed under the [Apache-2.0 License](./LICENSE).
