//! The app calls Sparkle from the Mac event loop. The Objective-C side checks
//! the main thread before accessing AppKit and owns the controller and blocks.
unsafe extern "C" {
    fn SBStartUpdates();
    fn SBCheckUpdates();
    fn SBUpdateState() -> i32;
    fn SBCheckDaily() -> bool;
    fn SBSetCheckDaily(enabled: bool);
    fn SBSetEditing(editing: bool);
}

pub fn start() {
    // SAFETY: These functions only exchange C scalars. No pointers or borrowed
    // Rust data escape, and off-main calls are rejected before touching state.
    unsafe { SBStartUpdates() }
}
pub fn check() {
    unsafe { SBCheckUpdates() }
}
pub fn status() -> i32 {
    unsafe { SBUpdateState() }
}
pub fn daily() -> bool {
    unsafe { SBCheckDaily() }
}
pub fn set_daily(enabled: bool) {
    unsafe { SBSetCheckDaily(enabled) }
}
pub fn editing(active: bool) {
    unsafe { SBSetEditing(active) }
}
