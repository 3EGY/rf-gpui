//! One window with some text, for measuring how soon the first frame arrives
//! (`GPUI_TRACE_START=1`, see `crates/gpui_renderer_d3d11/src/start_trace.rs`).
//! `GPUI_PROBE_X` and `GPUI_PROBE_Y` place the window.

use gpui::{
    App, Bounds, Context, Window, WindowBounds, WindowOptions, div, point, prelude::*, px, rgb,
    size,
};
use gpui_platform::application;

struct Probe;

impl Render for Probe {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .size_full()
            .justify_center()
            .items_center()
            .bg(rgb(0x1e6f50))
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
            size(px(500.0), px(300.0)),
        );
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| Probe),
        )
        .detach_and_log_err(cx);
    });
}
