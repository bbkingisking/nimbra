//! The AppKit pieces the app reaches for directly, in one place: a GPUI window's NSWindow
//! and content view, and the geometry types AppKit messages take and return. Every raw
//! AppKit call elsewhere starts from these.

use objc2::runtime::AnyObject;
use objc2::{Encode, Encoding, RefEncode, msg_send};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

/// `NSPoint` (`CGPoint`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NSPoint {
    pub x: f64,
    pub y: f64,
}

/// `NSSize` (`CGSize`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NSSize {
    pub width: f64,
    pub height: f64,
}

/// `NSRect` (`CGRect`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NSRect {
    pub origin: NSPoint,
    pub size: NSSize,
}

impl NSRect {
    #[cfg_attr(test, allow(dead_code))] // only the Mac web view uses it
    pub fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            origin: NSPoint { x, y },
            size: NSSize { width, height },
        }
    }
}

// SAFETY: the encodings of these structs on 64-bit macOS, whose layouts the `repr(C)`
// structs above match.
unsafe impl Encode for NSPoint {
    const ENCODING: Encoding = Encoding::Struct("CGPoint", &[f64::ENCODING, f64::ENCODING]);
}
// SAFETY: CGSize's encoding on 64-bit macOS, which the `repr(C)` NSSize above matches.
unsafe impl Encode for NSSize {
    const ENCODING: Encoding = Encoding::Struct("CGSize", &[f64::ENCODING, f64::ENCODING]);
}
// SAFETY: CGRect's encoding on 64-bit macOS, which the `repr(C)` NSRect above matches.
unsafe impl Encode for NSRect {
    const ENCODING: Encoding = Encoding::Struct("CGRect", &[NSPoint::ENCODING, NSSize::ENCODING]);
}

/// CoreGraphics' opaque CGImage, only ever behind a pointer (`CGImageRef`).
pub enum CGImage {}
// SAFETY: `CGImageRef`'s encoding, `^{CGImage=}`, which debug builds check messages against.
unsafe impl RefEncode for CGImage {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Encoding::Struct("CGImage", &[]));
}

/// The window's content view (GPUI's view), if it has one.
pub fn ns_view(window: &gpui::Window) -> Option<*mut AnyObject> {
    let handle = HasWindowHandle::window_handle(window).ok()?;
    let RawWindowHandle::AppKit(handle) = handle.as_raw() else {
        return None;
    };
    Some(handle.ns_view.as_ptr() as *mut AnyObject)
}

/// The window's NSWindow, if it has one. Only valid while `window` is (GPUI hands out a
/// `&Window` on the main thread only).
pub fn ns_window(window: &gpui::Window) -> Option<*mut AnyObject> {
    let view = ns_view(window)?;
    // SAFETY: the live content view of this window, on the main thread.
    let found: *mut AnyObject = unsafe { msg_send![view, window] };
    (!found.is_null()).then_some(found)
}

/// The start of an accessibility id that makes the window's node with that id host the
/// native view with the same `accessibilityIdentifier` (`NATIVE_VIEW_ID_PREFIX` in Nimbra's
/// GPUI patch, gpui_platform_macos): VoiceOver finds the view's content at that node.
const NATIVE_VIEW_ID_PREFIX: &str = "native-view:";

/// Gives `view` an identifier of its own (`kind` and a number) and returns it, for the
/// element the view shows in to take as its `accessibility_id`: the view's content (a web
/// view's page) is then in the window's accessibility tree there, where VoiceOver reads it.
///
/// # Safety
/// Main thread only, with a live NSView.
pub unsafe fn name_for_a11y(view: *mut AnyObject, kind: &str) -> gpui::SharedString {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let id = format!(
        "{NATIVE_VIEW_ID_PREFIX}{kind}-{}",
        NEXT.fetch_add(1, Ordering::Relaxed)
    );
    let string = objc2_foundation::NSString::from_str(&id);
    // SAFETY: a live view on the main thread, as the caller promises.
    let () = unsafe { msg_send![view, setAccessibilityIdentifier: &*string] };
    id.into()
}
