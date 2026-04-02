use common::{CaptureConfig, RawFrame, Result};
use std::sync::mpsc::Sender;

pub trait Capturer {
    fn new(config: CaptureConfig) -> Self;
    fn start(&self, tx: Sender<RawFrame>) -> Result<()>;
}

#[cfg(target_os = "linux")]
pub mod linux;
#[cfg(target_os = "linux")]
pub use linux::LinuxCapturer as NativeCapturer;

#[cfg(target_os = "windows")]
pub mod windows;
#[cfg(target_os = "windows")]
pub use windows::WindowsCapturer as NativeCapturer;

#[cfg(target_os = "macos")]
pub mod macos;
#[cfg(target_os = "macos")]
pub use macos::MacCapturer as NativeCapturer;

// Utility function to seamlessly hook capture in main logic using the aliased natively-compiled capturer!
pub fn start_capture(tx: Sender<RawFrame>, config: CaptureConfig) -> Result<()> {
    let capturer = NativeCapturer::new(config);
    capturer.start(tx)
}
