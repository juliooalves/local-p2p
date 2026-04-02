       // crates/common/src/config.rs
#[derive(Debug, Clone)]
pub struct CaptureConfig {
    pub target_fps: u32,
    pub monitor_index: usize,
}

#[derive(Debug, Clone)]
pub struct EncoderConfig {
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub bitrate_kbps: u32, // start with 5000 for 1080p
}

#[derive(Debug, Clone)]
pub struct TransportConfig {
    pub bind_addr: String,   // host side: "0.0.0.0:8000"
    pub connect_addr: String, // client side: "127.0.0.1:8000"
}

impl Default for CaptureConfig {
    fn default() -> Self {
        Self {
            target_fps: 60,
            monitor_index: 0,
        }
    }
}

impl Default for EncoderConfig {
    fn default() -> Self {
        Self {
            width: 1920,
            height: 1080,
            fps: 60,
            bitrate_kbps: 5000,
        }
    }
}
