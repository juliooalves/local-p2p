use common::{CaptureConfig, RawFrame, Result};
use std::sync::mpsc::Sender;
use crate::Capturer;

pub struct WindowsCapturer {
    config: CaptureConfig,
}

impl Capturer for WindowsCapturer {
    fn new(config: CaptureConfig) -> Self {
        println!("🪟 Initializing Private Desktop Session using DXGI/RDP for Windows...");
        Self { config }
    }

    fn start(&self, tx: Sender<RawFrame>) -> Result<()> {
        // Here we hook into desktop duplication APIs capturing only the private session
        println!("Windows: Virtual capture loop started.");
        todo!("Windows capture loop not completed yet")
    }
}
