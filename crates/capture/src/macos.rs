use common::{CaptureConfig, RawFrame, Result};
use std::sync::mpsc::Sender;
use crate::Capturer;

pub struct MacCapturer {
    config: CaptureConfig,
}

impl Capturer for MacCapturer {
    fn new(config: CaptureConfig) -> Self {
        println!("🍎 Initializing ScreenCaptureKit for isolated macOS window...");
        Self { config }
    }

    fn start(&self, tx: Sender<RawFrame>) -> Result<()> {
        println!("macOS: Virtual capture loop started.");
        todo!("macOS capture loop not completed yet")
    }
}
