//! Start-up trace marks, for finding what a program waits for before its first frame.
//!
//! With the environment variable `GPUI_TRACE_START` set, [`mark`] prints one line to stderr,
//! `gpui start: <step> at <ms> ms`, the milliseconds counted from the creation of the process (so
//! the time before `main` and the loader are in it). Without the variable a mark is one atomic
//! read and nothing else.

use std::sync::{
    Mutex,
    atomic::{AtomicU8, Ordering},
};

use windows::Win32::{
    Foundation::FILETIME,
    System::{
        SystemInformation::GetSystemTimePreciseAsFileTime,
        Threading::{GetCurrentProcess, GetProcessTimes},
    },
};

/// 0 not looked at yet, 1 off, 2 on.
static STATE: AtomicU8 = AtomicU8::new(0);

/// Steps that [`mark_once`] already printed.
static SEEN: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());

#[cold]
fn look() -> bool {
    let on = std::env::var_os("GPUI_TRACE_START").is_some();
    STATE.store(if on { 2 } else { 1 }, Ordering::Relaxed);
    on
}

/// Whether the marks are printed.
#[inline]
pub(crate) fn enabled() -> bool {
    match STATE.load(Ordering::Relaxed) {
        1 => false,
        2 => true,
        _ => look(),
    }
}

fn ticks(time: FILETIME) -> u64 {
    (u64::from(time.dwHighDateTime) << 32) | u64::from(time.dwLowDateTime)
}

fn since_process_start_ms() -> f64 {
    let (mut created, mut exited, mut kernel, mut user) = (
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
    );
    let known = unsafe {
        GetProcessTimes(
            GetCurrentProcess(),
            &mut created,
            &mut exited,
            &mut kernel,
            &mut user,
        )
    };
    if known.is_err() {
        return -1.0;
    }
    let now = unsafe { GetSystemTimePreciseAsFileTime() };
    // (FILETIME counts 100 ns)
    ticks(now).saturating_sub(ticks(created)) as f64 / 10_000.0
}

/// Prints `gpui start: <step> at <ms> ms` when `GPUI_TRACE_START` is set.
#[inline]
pub fn mark(step: &'static str) {
    if enabled() {
        eprintln!("gpui start: {step} at {:.1} ms", since_process_start_ms());
    }
}

/// Like [`mark`], for a step that happens again and again (a window, a frame): only the first
/// one is printed.
#[inline]
pub fn mark_once(step: &'static str) {
    if !enabled() {
        return;
    }
    {
        let mut seen = SEEN.lock().unwrap_or_else(|e| e.into_inner());
        if seen.contains(&step) {
            return;
        }
        seen.push(step);
    }
    mark(step);
}
