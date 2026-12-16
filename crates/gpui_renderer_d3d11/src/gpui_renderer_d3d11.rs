#![cfg(target_os = "windows")]

mod directx_atlas;
mod directx_devices;
mod directx_renderer;
#[cfg(any(test, feature = "headless-renderer"))]
mod headless;
mod start_trace;

use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::time::Duration;

use anyhow::{Context, Result};
use windows::Win32::Foundation::HWND;

use directx_devices::{
    DirectXDevices, software_rendering_requested, try_to_recover_from_device_lost,
};
pub use directx_devices::{gpu_device_ms, set_software_rendering, software_rendering};
pub use directx_renderer::{D3D11Renderer, set_refresh_period};
#[cfg(any(test, feature = "headless-renderer"))]
pub use headless::D3D11HeadlessRenderer;
pub use start_trace::{mark as start_mark, mark_once as start_mark_once};

/// Text rendering preferences used by the D3D11 glyph shaders.
#[derive(Clone, Copy)]
pub struct FontRenderingParams {
    pub gamma_ratios: [f32; 4],
    pub grayscale_enhanced_contrast: f32,
    pub subpixel_enhanced_contrast: f32,
    pub is_bgr: bool,
}

/// The first DirectX devices, being made on a helper thread.
///
/// A program that starts one of these at the top of its start-up and hands it to
/// [`D3D11Session::with_early_devices`] when it needs the devices has the device made while it sets
/// up the rest (the text system and the platform window each take about as long as a discrete
/// card's device, so the two used to add up). The hand-off waits for the thread, so nothing can
/// draw before the device exists, and the thread only makes devices: it waits for nothing the
/// starting thread holds.
pub struct EarlyDevices(std::thread::JoinHandle<Result<DirectXDevices>>);

impl EarlyDevices {
    /// Starts making the devices. `None` when the thread cannot be started: the devices are then
    /// made where they are asked for, as without this.
    pub fn start() -> Option<Self> {
        std::thread::Builder::new()
            .name("gpui-devices".into())
            .spawn(|| {
                start_trace::mark("device thread begins");
                DirectXDevices::new()
            })
            .ok()
            .map(Self)
    }

    fn finish(self) -> Result<DirectXDevices> {
        start_trace::mark("devices join begins");
        let joined = self.0.join();
        start_trace::mark("devices taken over");
        match joined {
            // (a request for software rendering that came after the thread started)
            Ok(Ok(devices)) if devices.software || !software_rendering_requested() => Ok(devices),
            Ok(Ok(_)) => DirectXDevices::new(),
            // Failed, or panicked, on the helper thread: once more here, as without the helper.
            Ok(Err(err)) => {
                log::warn!("the early DirectX devices failed ({err:#}); trying again");
                DirectXDevices::new()
            }
            Err(_) => {
                log::warn!("the early DirectX devices panicked; trying again");
                DirectXDevices::new()
            }
        }
    }
}

/// Shared D3D11 devices for windows in one graphics session.
#[derive(Clone)]
pub struct D3D11Session {
    devices: DirectXDevices,
    disable_direct_composition: bool,
    invalidate_devices: Arc<AtomicBool>,
}

impl D3D11Session {
    /// Creates the device set shared by the windows of a platform instance.
    pub fn new(disable_direct_composition: bool) -> Result<Self> {
        Self::with_early_devices(None, disable_direct_composition)
    }

    /// Like [`new`](Self::new), taking the devices from `early` (waiting for them) when given.
    pub fn with_early_devices(
        early: Option<EarlyDevices>,
        disable_direct_composition: bool,
    ) -> Result<Self> {
        let devices = match early {
            Some(early) => early.finish(),
            None => DirectXDevices::new(),
        }
        .context("Creating DirectX devices")?;
        Ok(Self {
            devices,
            disable_direct_composition,
            invalidate_devices: Arc::new(AtomicBool::new(false)),
        })
    }

    /// Whether windows need a DirectComposition presentation target.
    pub fn uses_direct_composition(&self) -> bool {
        !self.disable_direct_composition
    }

    /// Whether `renderer` draws with this session's devices, that is, was not made (or left
    /// behind) by a replacement of the devices.
    pub fn renderer_is_current(&self, renderer: &D3D11Renderer) -> bool {
        renderer.uses_devices(&self.devices)
    }

    /// Creates the renderer for a window with the platform's font preferences.
    pub fn create_renderer(
        &self,
        hwnd: HWND,
        font_params: FontRenderingParams,
    ) -> Result<D3D11Renderer> {
        D3D11Renderer::new(
            hwnd,
            &self.devices,
            self.disable_direct_composition,
            font_params,
            self.invalidate_devices.clone(),
        )
        .context("Creating DirectX renderer")
    }

    /// Rebuilds one window's resources using the recovered session's devices.
    pub fn recover_renderer(&self, renderer: &mut D3D11Renderer) -> Result<()> {
        renderer.handle_device_lost(&self.devices)
    }

    /// True for snapshots of the same session, including after device replacement.
    pub fn same_session(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.invalidate_devices, &other.invalidate_devices)
    }

    /// Returns a check for the frame thread. On device loss the callback receives
    /// the replacement session snapshot to install before drawing again.
    pub fn device_monitor(
        &self,
        on_recovered: impl Fn(&D3D11Session) + Send + 'static,
    ) -> impl FnMut() -> Result<()> + Send + 'static {
        let mut graphics = self.clone();
        // A test's way to run the recovery without losing a device: every so many milliseconds
        // (`GPUI_TEST_DEVICE_LOST_MS`). The clock is not read when the variable is not set.
        let test_lost_every = std::env::var("GPUI_TEST_DEVICE_LOST_MS")
            .ok()
            .and_then(|value| value.trim().parse::<u64>().ok())
            .map(Duration::from_millis);
        let mut test_lost_at = std::time::Instant::now();
        move || {
            let device_lost = unsafe { graphics.devices.device.GetDeviceRemovedReason() };
            let invalidated = graphics.invalidate_devices.swap(false, Ordering::Acquire);
            let test_lost = test_lost_every.is_some_and(|every| {
                let due = test_lost_at.elapsed() >= every;
                if due {
                    test_lost_at = std::time::Instant::now();
                }
                due
            });
            if let Err(error) = device_lost {
                log::error!("DirectX device lost detected: {error:?}");
            } else if !(invalidated || test_lost) {
                return Ok(());
            }

            // Recreating the device too soon after loss can leave windows blank.
            std::thread::sleep(Duration::from_millis(350));
            graphics.devices = try_to_recover_from_device_lost(|| {
                DirectXDevices::new()
                    .context("Failed to recreate new DirectX devices after device lost")
            })?;
            log::info!("DirectX devices successfully recreated.");

            on_recovered(&graphics);
            Ok(())
        }
    }
}

#[cfg(test)]
mod early_devices_tests {
    use super::*;

    #[test]
    fn devices_made_on_a_helper_thread_come_to_the_session() -> Result<()> {
        let early = EarlyDevices::start().expect("a thread can be started");
        let session = D3D11Session::with_early_devices(Some(early), false)?;
        // The hand-off waited for the thread: the device exists and works.
        unsafe { session.devices.device.GetDeviceRemovedReason() }?;
        assert!(session.uses_direct_composition());
        Ok(())
    }
}
