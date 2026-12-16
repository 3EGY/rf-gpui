//! One window with some text, for measuring how soon the first frame arrives
//! (`GPUI_TRACE_START=1`, see `crates/gpui_renderer_d3d11/src/start_trace.rs`).
//! `GPUI_PROBE_X` and `GPUI_PROBE_Y` place the window, `GPUI_PROBE_W` and `GPUI_PROBE_H` size it (a
//! program's window is large, and what a frame costs on the CPU depends on its size). `GPUI_PROBE_BUSY_MS=<ms>` keeps the window
//! drawing a changing colour for that long after the first frame, as a program does while its
//! content arrives.

use gpui::{
    App, Bounds, Context, Window, WindowBounds, WindowOptions, div, point, prelude::*, px, rgb,
    size,
};
use gpui_platform::application;

struct Probe {
    started: std::time::Instant,
    busy_ms: u128,
    frames: u32,
}

impl Render for Probe {
    fn render(&mut self, window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let busy = self.started.elapsed().as_millis() < self.busy_ms;
        if busy {
            window.request_animation_frame();
            self.frames += 1;
        }
        div()
            .flex()
            .size_full()
            .justify_center()
            .items_center()
            // (the colour of the still window is 0x1e6f50)
            .bg(rgb(if busy {
                0x1e6f50 + (self.frames % 8)
            } else {
                0x1e6f50
            }))
            .text_xl()
            .text_color(rgb(0xffffff))
            .child("start probe: first frame")
    }
}

fn number(name: &str, default: f32) -> f32 {
    std::env::var(name)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

fn main() {
    application().run(|cx: &mut App| {
        let bounds = Bounds::new(
            point(
                px(number("GPUI_PROBE_X", 2700.0)),
                px(number("GPUI_PROBE_Y", 100.0)),
            ),
            size(
                px(number("GPUI_PROBE_W", 500.0)),
                px(number("GPUI_PROBE_H", 300.0)),
            ),
        );
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| {
                cx.new(|_| Probe {
                    started: std::time::Instant::now(),
                    busy_ms: number("GPUI_PROBE_BUSY_MS", 0.0) as u128,
                    frames: 0,
                })
            },
        )
        .detach_and_log_err(cx);
    });
}
