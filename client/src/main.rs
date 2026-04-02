use common::signaling::{PeerType, SignalingMessage};
use futures_util::{SinkExt, StreamExt};
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::Message;
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let url = "ws://localhost:8080/ws";
    println!("💻 Client trying to connect to Signaling Server at {}...", url);

    let (mut ws_stream, _) = connect_async(url).await?;
    println!("✅ Client connected successfully!");

    let client_id = format!("client_{}", env::process_id());

    // Register as Client
    let register_msg = SignalingMessage::register(client_id.clone(), PeerType::Client);
    let payload = serde_json::to_string(&register_msg)?;
    
    ws_stream.send(Message::Text(payload.into())).await?;
    println!("📡 Registered Client Identity: {}", client_id);

    // Now a client would normally send an "offer" SignalingMessage targeting a known Host ID
    println!("👀 Waiting for host SDP responses...");

    while let Some(msg) = ws_stream.next().await {
        let msg = msg?;
        if msg.is_text() {
            println!("Received back from network: {}", msg.to_text()?);
        }
    }

    Ok(())
}
