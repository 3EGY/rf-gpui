#![cfg(target_os = "windows")]

mod autohint;
mod clipboard;
mod demand;
#[cfg(test)]
mod demand_live_test;
mod destination_list;
#[cfg(test)]
mod device_lost_live_test;
mod dialog;
mod direct_write;
mod dispatcher;
mod display;
pub mod dnd_hint;
mod graphics;
mod keyboard;
mod messages;
mod platform;
mod reentry;
mod system_notifications;
mod system_settings;
mod touch_pan;
mod util;
mod vsync;
mod wic;
mod window;
mod wrapper;

pub use platform::WindowsPlatform;
pub use window::{KEEP_ACTIVE_LOOK, SMOOTH_SCROLL};

/// The app's own light / dark for every window's frame and system backdrop (`None`: follow
/// Windows). Windows made afterwards get it before they are first shown, and a change of Windows'
/// appearance no longer overrides it; the app sets it again on windows that are already open.
/// `Window::appearance` keeps reporting the system's appearance.
pub fn set_frame_dark(dark: Option<bool>) {
    let choice = match dark {
        None => 0,
        Some(false) => 1,
        Some(true) => 2,
    };
    util::FRAME_DARK.store(choice, std::sync::atomic::Ordering::Relaxed);
}

// `cfg(test)` here doesn't build `gpui_renderer_d3d11`'s headless renderer; only its features do.
#[cfg(all(feature = "d3d11", feature = "headless-renderer"))]
pub use gpui_renderer_d3d11::D3D11HeadlessRenderer;

/// Returns a new DirectWrite text system, without a [`WindowsPlatform`].
///
/// A headless [`WindowsPlatform`] shapes no text, so code that needs real text shaping without a
/// window, such as tests and benchmarks, builds the text system directly.
pub fn text_system() -> anyhow::Result<std::sync::Arc<dyn gpui::PlatformTextSystem>> {
    Ok(std::sync::Arc::new(
        direct_write::DirectWriteTextSystem::new()?,
    ))
}
