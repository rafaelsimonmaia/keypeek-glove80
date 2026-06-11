use objc2_app_kit::{NSView, NSWindowCollectionBehavior};
use raw_window_handle::{AppKitWindowHandle, HasWindowHandle, RawWindowHandle};

/// Show the overlay on every macOS Space and above fullscreen apps.
pub fn configure_all_spaces(frame: &eframe::Frame) -> bool {
    let Ok(handle) = frame.window_handle() else {
        return false;
    };

    let RawWindowHandle::AppKit(appkit_handle) = handle.as_raw() else {
        return false;
    };

    let Some(ns_view) = ns_view_from_handle(&appkit_handle) else {
        return false;
    };

    let Some(ns_window) = ns_view.window() else {
        return false;
    };

    let behavior = ns_window.collectionBehavior()
        | NSWindowCollectionBehavior::CanJoinAllSpaces
        | NSWindowCollectionBehavior::FullScreenAuxiliary
        | NSWindowCollectionBehavior::Stationary
        | NSWindowCollectionBehavior::IgnoresCycle;

    ns_window.setCollectionBehavior(behavior);
    true
}

fn ns_view_from_handle(handle: &AppKitWindowHandle) -> Option<&NSView> {
    let ns_view_ptr = handle.ns_view.as_ptr().cast::<NSView>();

    if ns_view_ptr.is_null() {
        return None;
    }

    // SAFETY: pointer is non-null and owned by the windowing system for the window lifetime.
    #[expect(unsafe_code)]
    unsafe {
        ns_view_ptr.as_ref()
    }
}
