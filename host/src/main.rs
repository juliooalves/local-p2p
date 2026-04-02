use common::signaling::{PeerType, SignalingMessage};
use futures_util::{SinkExt, StreamExt};
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::Message;
use std::env;

/// OS-specific Capture Initializer (Scaffold)
fn initialize_capture_modules() {
    #[cfg(target_os = "windows")]
    println!("🪟 Windows OS detected! Initializing DXGI Desktop Duplication API and XInput hooks...");
    
    #[cfg(target_os = "linux")]
    println!("🐧 Linux OS detected! Checking for Wayland / X11 Compositors (Gamescope/Xvfb)...");
    
    #[cfg(target_os = "macos")]
    println!("🍎 macOS detected! Initializing AVFoundation ScreenCaptureKit and Quartz hooks...");
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. First dynamically analyze and adjust our approach based on the operating system
    println!("🔍 Analyzing Hardware & OS Environment...");
    initialize_capture_modules();

    // 2. ONLY after configuring local endpoints safely, we talk to the Go Signaling router
    let url = "ws://localhost:8080/ws";
    println!("🔌 Host connecting to Go Signaling Server at {}...", url);

    let (mut ws_stream, _) = connect_async(url).await?;
    println!("✅ Host connected successfully!");

    // Generate Host ID
    let host_id = format!("host_{}", env::process_id());

    // Register 
    let register_msg = SignalingMessage::register(host_id.clone(), PeerType::Host);
    let payload = serde_json::to_string(&register_msg)?;
    ws_stream.send(Message::Text(payload.into())).await?;
    println!("📡 Registered Host Identity: {}", host_id);


    while let Some(msg) = ws_stream.next().await {
        let msg = msg?;
        if msg.is_text() {
            let parsed_msg: SignalingMessage = serde_json::from_str(&msg.to_text()?)?;
            match parsed_msg.msg_type.as_str() {
                "offer" => {
                    println!("📥 Received WebRTC SDP Offer from {:?}", parsed_msg.sender_id);
                    // Map the MediaStreamTrack internally over RTCPeerConnection to send Video Buffers
                },
                _ => println!("Received routed message: {:?}", parsed_msg.msg_type),
            }
        }
    }

    Ok(())
}
