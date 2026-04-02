use common::{CaptureConfig, RawFrame, Result};
use std::sync::mpsc::Sender;
use crate::Capturer;

pub struct LinuxCapturer {
    config: CaptureConfig,
}

impl Capturer for LinuxCapturer {
    fn new(config: CaptureConfig) -> Self {
        println!("🐧 Initializing strict Virtual Framebuffer Capture (Gamescope/wayland) for Linux...");
        Self { config }
    }

    fn start(&self, tx: Sender<RawFrame>) -> Result<()> {
        // Here we hook into Gamescope or Xvfb compositor and pipe the captured
        // raw byte buffers into the Sender loop for encoding!
        println!("Linux: Virtual capture loop started.");
        todo!("Linux capture loop not completed yet")
    }
}
