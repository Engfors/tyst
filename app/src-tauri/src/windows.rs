//! Windows: the floating meeting window (SPEC 8.3), the dictation pill (8.4), settings (8.6)
//! and onboarding (8.5).
//!
//! The meeting window must never take keyboard focus from the meeting app (SPEC 8.1). It is
//! created unfocused and non-focusable, always on top, without decorations or a taskbar entry;
//! it only becomes focusable while the "Name this meeting" field waits for typing. On KDE and
//! Hyprland, where clients cannot keep themselves on top or position themselves, a window rule
//! keeps it on top ([`crate::kwin`], [`crate::hyprland`]) and the compositor reports its position
//! when it hides and restores it when it shows ([`crate::desktop`]).

use std::sync::atomic::{AtomicBool, Ordering};

use tauri::{AppHandle, LogicalSize, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent};

use crate::config::WindowGeometry;
use crate::state::AppState;

pub const MEETING: &str = "meeting";
pub const PILL: &str = "pill";
pub const SETTINGS: &str = "settings";
pub const ONBOARDING: &str = "onboarding";
/// Window titles; the KWin and Hyprland rules match them.
pub const MEETING_TITLE: &str = "Tyst Meeting";
pub const PILL_TITLE: &str = "Tyst Dictation";
/// The pill window: wide enough for two lines of live text, tall enough for four lines of
/// preview; the visible pill sits at its bottom and the rest is transparent.
pub const PILL_SIZE: (f64, f64) = (560.0, 168.0);
/// Gap between the pill window and the bottom of the work area (above the Dock or panel).
pub const PILL_BOTTOM: f64 = 48.0;

/// Whether the meeting window was last shown or hidden. Tracked here because on Linux
/// `show()`/`hide()` are queued to the GTK loop, so `is_visible()` still reports the old state
/// right after the call and the tray label would be computed from it.
static MEETING_SHOWN: AtomicBool = AtomicBool::new(false);

/// Whether the meeting window takes typing (the name prompt).
static MEETING_TYPING: AtomicBool = AtomicBool::new(false);

fn meeting_window(app: &AppHandle) -> tauri::Result<WebviewWindow> {
    if let Some(w) = app.get_webview_window(MEETING) {
        return Ok(w);
    }
    let cfg = app.state::<AppState>().config();
    let mut b = WebviewWindowBuilder::new(app, MEETING, WebviewUrl::App("meeting.html".into()))
        .title(MEETING_TITLE)
        .inner_size(420.0, 260.0)
        .min_inner_size(260.0, 44.0)
        .decorations(false)
        .transparent(true)
        .shadow(true)
        .always_on_top(true)
        .visible_on_all_workspaces(true)
        .skip_taskbar(true)
        .resizable(true)
        .focused(false)
        .focusable(false)
        .visible(false);
    // Restore the geometry saved for the primary display (the window is placed before it is
    // shown; per-display positions are applied once it knows its monitor).
    if let Some(g) = primary_geometry(app, &cfg.meetings.window) {
        b = b.position(g.x, g.y).inner_size(g.width, g.height);
    }
    let w = b.build()?;
    #[cfg(target_os = "macos")]
    show_over_full_screen(&w);
    let handle = app.clone();
    w.on_window_event(move |e| match e {
        WindowEvent::Moved(_) | WindowEvent::Resized(_) => remember_geometry(&handle),
        WindowEvent::CloseRequested { api, .. } => {
            api.prevent_close();
            hide_meeting(&handle);
        }
        _ => {}
    });
    Ok(w)
}

fn primary_geometry(
    app: &AppHandle,
    saved: &std::collections::BTreeMap<String, WindowGeometry>,
) -> Option<WindowGeometry> {
    let name = app.primary_monitor().ok().flatten().and_then(|m| m.name().cloned())?;
    saved.get(&name).copied()
}

/// Keeps the window's position and size for the display it is on (written to disk when the
/// window hides).
fn remember_geometry(app: &AppHandle) {
    let Some(w) = app.get_webview_window(MEETING) else { return };
    let Ok(scale) = w.scale_factor() else { return };
    let (Ok(pos), Ok(size)) = (w.outer_position(), w.inner_size()) else { return };
    let Some(monitor) = w.current_monitor().ok().flatten().and_then(|m| m.name().cloned()) else { return };
    let pos = pos.to_logical::<f64>(scale);
    let size = size.to_logical::<f64>(scale);
    let g = WindowGeometry { x: pos.x, y: pos.y, width: size.width, height: size.height };
    app.state::<AppState>().config.lock().expect("config lock").meetings.window.insert(monitor, g);
}

pub fn show_meeting(app: &AppHandle) {
    match meeting_window(app) {
        Ok(w) => {
            // show() must not activate: the window is non-focusable until the name prompt.
            let _ = w.show();
            MEETING_SHOWN.store(true, Ordering::Release);
            crate::tray::refresh(app);
            // KDE and Hyprland place new windows themselves; put it back where the user left it.
            #[cfg(target_os = "linux")]
            if let Some(pos) = crate::desktop::stored_meeting_origin(&app.state::<AppState>().config().meetings) {
                let app = app.clone();
                tauri::async_runtime::spawn(async move {
                    app.state::<crate::desktop::Desktop>().restore_meeting_position(pos).await;
                });
            }
        }
        Err(e) => log::error!("meeting window: {e}"),
    }
}

pub fn hide_meeting(app: &AppHandle) {
    MEETING_SHOWN.store(false, Ordering::Release);
    crate::tray::refresh(app);
    // KDE and Hyprland: ask the compositor where the window is before it disappears.
    #[cfg(target_os = "linux")]
    if crate::desktop::compositor_manages_windows() && app.get_webview_window(MEETING).is_some() {
        let app = app.clone();
        tauri::async_runtime::spawn(async move {
            app.state::<crate::desktop::Desktop>().remember_meeting_position(&app).await;
            finish_hide(&app);
        });
        return;
    }
    finish_hide(app);
}

fn finish_hide(app: &AppHandle) {
    // Shown again while the position was being read: leave it up.
    if MEETING_SHOWN.load(Ordering::Acquire) {
        return;
    }
    if let Some(w) = app.get_webview_window(MEETING) {
        let _ = w.hide();
        let _ = w.set_focusable(false);
    }
    if let Err(e) = app.state::<AppState>().config().save() {
        log::error!("saving config: {e}");
    }
}

pub fn meeting_visible(app: &AppHandle) -> bool {
    MEETING_SHOWN.load(Ordering::Acquire) && app.get_webview_window(MEETING).is_some()
}

pub fn toggle_meeting(app: &AppHandle) {
    if meeting_visible(app) { hide_meeting(app) } else { show_meeting(app) }
}

/// Lets the meeting window take focus for the name prompt (SPEC 8.3, the one explicit exception
/// to "never steal focus"), and gives it back afterwards.
pub fn focus_for_typing(app: &AppHandle, on: bool) {
    MEETING_TYPING.store(on, Ordering::Relaxed);
    let Some(w) = app.get_webview_window(MEETING) else { return };
    let _ = w.set_focusable(on);
    if on {
        let _ = w.set_focus();
        // Hyprland's no_initial_focus rule does not block a later, explicit focus. The client's
        // activate request is not enough on its own when the compositor ignores it.
        #[cfg(target_os = "linux")]
        if tyst_platform::hyprland::is_hyprland() {
            let app = app.clone();
            tauri::async_runtime::spawn(async move {
                app.state::<crate::desktop::Desktop>().focus_meeting_window().await;
            });
        }
    }
}

/// macOS: the app that was last in front other than Tyst (0: none yet).
#[cfg(target_os = "macos")]
static LAST_OTHER_APP: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);

/// macOS: keeps [`LAST_OTHER_APP`] current, so a click in the meeting window can hand the
/// keyboard back to the meeting app.
#[cfg(target_os = "macos")]
pub fn track_front_app() {
    let own = std::process::id() as i32;
    let _ = std::thread::Builder::new().name("front-app".into()).spawn(move || {
        loop {
            if let Some(pid) = tyst_platform::macos_input::frontmost_app()
                && pid != own
            {
                LAST_OTHER_APP.store(pid, Ordering::Relaxed);
            }
            std::thread::sleep(std::time::Duration::from_millis(250));
        }
    });
}

/// macOS: a click in the meeting window activates Tyst even though the window cannot take
/// focus, and the meeting app loses the keyboard until it is clicked again. Bringing the app that
/// was in front back gives it the keyboard again. Elsewhere the window rule (KDE) or the
/// non-focusable window already keeps focus where it was.
pub fn give_back_focus(app: &AppHandle) {
    if MEETING_TYPING.load(Ordering::Relaxed) {
        return;
    }
    #[cfg(target_os = "macos")]
    {
        let pid = LAST_OTHER_APP.load(Ordering::Relaxed);
        log::info!("meeting window clicked, giving focus back to process {pid}");
        if pid > 0 && !tyst_platform::macos_input::activate_app(pid) {
            log::info!("the app that was in front is gone");
        }
    }
    let _ = app;
}

/// Grows or shrinks the window between the full and the one-line compact layout.
pub fn set_compact(app: &AppHandle, compact: bool) {
    let st = app.state::<AppState>();
    st.config.lock().expect("config lock").meetings.compact = compact;
    if let Some(w) = app.get_webview_window(MEETING) {
        let width = w
            .inner_size()
            .ok()
            .and_then(|s| w.scale_factor().ok().map(|f| s.to_logical::<f64>(f).width))
            .unwrap_or(420.0);
        let _ = w.set_size(LogicalSize::new(width, if compact { 44.0 } else { 260.0 }));
    }
}

fn pill_window(app: &AppHandle) -> tauri::Result<WebviewWindow> {
    if let Some(w) = app.get_webview_window(PILL) {
        return Ok(w);
    }
    let w = WebviewWindowBuilder::new(app, PILL, WebviewUrl::App("pill.html".into()))
        .title(PILL_TITLE)
        .inner_size(PILL_SIZE.0, PILL_SIZE.1)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .always_on_top(true)
        .visible_on_all_workspaces(true)
        .skip_taskbar(true)
        .resizable(false)
        .focused(false)
        .visible(false)
        .build()?;
    #[cfg(target_os = "macos")]
    show_over_full_screen(&w);
    let handle = app.clone();
    w.on_window_event(move |e| {
        if let WindowEvent::CloseRequested { api, .. } = e {
            api.prevent_close();
            crate::dictation::send(&handle, crate::dictation::Cmd::Discard);
        }
    });
    Ok(w)
}

/// Creates the pill hidden, so the first dictation does not wait for the webview to load.
pub fn prepare_pill(app: &AppHandle) {
    if let Err(e) = pill_window(app) {
        log::error!("pill window: {e}");
    }
}

/// Shows the pill. With `focus` it takes the keyboard (Esc, Tab, Enter, editing) until it hides;
/// the window the user was in gets it back when the pill hides or pastes. Placement at the
/// bottom centre of the focused screen is done by the caller on KDE and Hyprland ([`crate::desktop`]).
pub fn show_pill(app: &AppHandle, focus: bool) -> Option<WebviewWindow> {
    let w = match pill_window(app) {
        Ok(w) => w,
        Err(e) => {
            log::error!("pill window: {e}");
            return None;
        }
    };
    let _ = w.set_focusable(focus);
    if crate::desktop::places_windows() {
        place_pill(&w);
    }
    let _ = w.show();
    if focus {
        let _ = w.set_focus();
    }
    Some(w)
}

/// Bottom centre of the display under the mouse pointer (or the primary one), for platforms
/// where the app can position its own windows.
fn place_pill(w: &WebviewWindow) {
    let monitor = w
        .cursor_position()
        .ok()
        .and_then(|p| w.monitor_from_point(p.x, p.y).ok().flatten())
        .or_else(|| w.primary_monitor().ok().flatten());
    let Some(m) = monitor else { return };
    let scale = m.scale_factor();
    let area = m.work_area();
    let pos = area.position.to_logical::<f64>(scale);
    let size = area.size.to_logical::<f64>(scale);
    let x = pos.x + (size.width - PILL_SIZE.0) / 2.0;
    let y = pos.y + size.height - PILL_SIZE.1 - PILL_BOTTOM;
    let _ = w.set_position(tauri::LogicalPosition::new(x, y));
}

pub fn hide_pill(app: &AppHandle) {
    if let Some(w) = app.get_webview_window(PILL) {
        let _ = w.hide();
        let _ = w.set_focusable(false);
    }
}

/// Settings and onboarding: ordinary windows that open in front with the keyboard, also when
/// they are already open behind other windows or minimized.
fn show_simple(app: &AppHandle, label: &str, url: &str, title: &str, size: (f64, f64)) {
    if let Some(w) = app.get_webview_window(label) {
        let _ = w.eval(format!("window.location.replace('{url}')"));
        let _ = w.unminimize();
        let _ = w.show();
        bring_to_front(&w);
        return;
    }
    let built = WebviewWindowBuilder::new(app, label, WebviewUrl::App(url.into()))
        .title(title)
        .inner_size(size.0, size.1)
        .min_inner_size(480.0, 400.0)
        .center()
        .focused(true)
        .build();
    match built {
        Ok(w) => bring_to_front(&w),
        Err(e) => log::error!("{label} window: {e}"),
    }
}

/// Gives the window the keyboard and raises it above other apps' windows. A new window is only
/// made key by the toolkit, and on macOS it opens behind the app in front unless Tyst is
/// activated too (which macOS 14 may refuse, so the window is also raised regardless).
fn bring_to_front(w: &WebviewWindow) {
    let _ = w.set_focus();
    #[cfg(target_os = "macos")]
    {
        let w = w.clone();
        let _ = w.clone().run_on_main_thread(move || match w.ns_window() {
            // SAFETY: the pointer comes from a live window, on the main thread.
            Ok(ns) => unsafe { tyst_platform::macos_window::bring_to_front(ns) },
            Err(e) => log::warn!("raising {}: {e}", w.label()),
        });
    }
}

/// macOS: the meeting window and the pill float over apps in full screen. Tyst has a Dock
/// icon, so `visible_on_all_workspaces` alone no longer gets them there.
#[cfg(target_os = "macos")]
fn show_over_full_screen(w: &WebviewWindow) {
    let w = w.clone();
    let _ = w.clone().run_on_main_thread(move || match w.ns_window() {
        // SAFETY: the pointer comes from a live window, on the main thread.
        Ok(ns) => unsafe { tyst_platform::macos_window::show_over_full_screen(ns) },
        Err(e) => log::warn!("full screen behaviour of {}: {e}", w.label()),
    });
}

/// Settings, optionally opened on a tab ("about", "models", …).
pub fn show_settings(app: &AppHandle, tab: Option<&str>) {
    let url = match tab {
        Some(t) => format!("settings.html#{t}"),
        None => "settings.html".into(),
    };
    show_simple(app, SETTINGS, &url, "Tyst Settings", (680.0, 540.0));
}

pub fn show_onboarding(app: &AppHandle) {
    show_simple(app, ONBOARDING, "onboarding.html", "Welcome to Tyst", (600.0, 520.0));
}

pub fn close(app: &AppHandle, label: &str) {
    if let Some(w) = app.get_webview_window(label) {
        let _ = w.close();
    }
}
