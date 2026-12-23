//! Work in progress: window capture through Apple's ScreenCaptureKit, meant
//! to replace `xcap` (see `spawn_capture_thread` in `main.rs`) for faster,
//! GPU-scaled capture. Not used by the app yet.

use screencapturekit::prelude::*;

/// Exploration helper: lists the displays, windows and applications that
/// ScreenCaptureKit can capture and prints them with `dbg!`.
pub fn test() -> Result<(), Box<dyn std::error::Error>> {
    let content = SCShareableContent::get()?;
    let layer2 = content.applications();
    dbg!(&content);
    dbg!(&layer2);
    Ok(())
}
