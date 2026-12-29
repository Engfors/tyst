//! macOS window placement helpers the windowing toolkit does not offer: bringing a window to the
//! front even when another app is active, and letting the floating windows show over apps in
//! full screen. Every function must run on the main thread and takes the `NSWindow` pointer that
//! Tauri's `ns_window()` returns.

use std::ffi::c_void;

use objc2::MainThreadMarker;
use objc2_app_kit::{NSApplication, NSWindow, NSWindowCollectionBehavior};

/// Activates Tyst and puts the window in front of every other app's windows with the keyboard.
///
/// macOS 14 made activation cooperative: a request from an app the user did not click can be
/// refused, and a window that is only made key then opens behind the app in front.
/// `orderFrontRegardless` raises the window either way, so it is never hidden.
///
/// # Safety
/// `ns_window` must be a live `NSWindow`.
pub unsafe fn bring_to_front(ns_window: *mut c_void) {
    let Some(mtm) = MainThreadMarker::new() else {
        log::warn!("bring_to_front called off the main thread");
        return;
    };
    // SAFETY: the caller passes a live NSWindow and we are on the main thread.
    let Some(window) = (unsafe { ns_window.cast::<NSWindow>().as_ref() }) else { return };
    let app = NSApplication::sharedApplication(mtm);
    #[allow(deprecated)] // `activate()` is macOS 14+; this one works everywhere Tyst runs.
    app.activateIgnoringOtherApps(true);
    if window.isMiniaturized() {
        window.deminiaturize(None);
    }
    window.makeKeyAndOrderFront(None);
    window.orderFrontRegardless();
}

/// Lets a floating window (meeting window, dictation pill) show over an app in full screen.
/// An app with a Dock icon only gets there with `FullScreenAuxiliary`; a menu bar only app
/// got there without it.
///
/// # Safety
/// `ns_window` must be a live `NSWindow`.
pub unsafe fn show_over_full_screen(ns_window: *mut c_void) {
    if MainThreadMarker::new().is_none() {
        log::warn!("show_over_full_screen called off the main thread");
        return;
    }
    // SAFETY: the caller passes a live NSWindow and we are on the main thread.
    let Some(window) = (unsafe { ns_window.cast::<NSWindow>().as_ref() }) else { return };
    let behavior = window.collectionBehavior()
        | NSWindowCollectionBehavior::CanJoinAllSpaces
        | NSWindowCollectionBehavior::FullScreenAuxiliary;
    window.setCollectionBehavior(behavior);
}
