use anyhow::Result;
use webrtc::api::APIBuilder;
use webrtc::peer_connection::configuration::RTCConfiguration;
use webrtc::peer_connection::peer_connection_state::RTCPeerConnectionState;
use webrtc::peer_connection::RTCPeerConnection;
use webrtc::data_channel::RTCDataChannel;
use webrtc::ice_transport::ice_server::RTCIceServer;
use std::sync::Arc;

pub struct P2PConnection {
    pub peer_connection: Arc<RTCPeerConnection>,
}

impl P2PConnection {
    pub async fn new() -> Result<Self> {
        // Create a WebRTC API instance
        let api = APIBuilder::new().build();

        // Prepare the configuration, adding Google's public STUN servers for NAT Traversal
        let config = RTCConfiguration {
            ice_servers: vec![RTCIceServer {
                urls: vec!["stun:stun.l.google.com:19302".to_owned()],
                ..Default::default()
            }],
            ..Default::default()
        };

        // Create a new RTCPeerConnection
        let peer_connection = Arc::new(api.new_peer_connection(config).await?);

        // Set the handler for Peer connection state
        peer_connection.on_peer_connection_state_change(Box::new(move |s: RTCPeerConnectionState| {
            println!("Peer Connection State has changed: {s}");
            Box::pin(async {})
        }));

        Ok(Self { peer_connection })
    }

    pub async fn create_data_channel(&self, label: &str) -> Result<Arc<RTCDataChannel>> {
        let data_channel = self.peer_connection.create_data_channel(label, None).await?;
        
        data_channel.on_open(Box::new(|| {
            println!("Data channel opened!");
            Box::pin(async {})
        }));

        data_channel.on_message(Box::new(|msg| {
            let msg_str = String::from_utf8(msg.data.to_vec()).unwrap_or_else(|_| "[Binary Data]".to_string());
            println!("Message from DataChannel: {}", msg_str);
            Box::pin(async {})
        }));

        Ok(data_channel)
    }

    pub async fn create_offer(&self) -> Result<webrtc::peer_connection::sdp::session_description::RTCSessionDescription> {
        let offer = self.peer_connection.create_offer(None).await?;
        self.peer_connection.set_local_description(offer.clone()).await?;
        Ok(offer)
    }

    pub async fn set_remote_description(&self, sdp: &str, is_offer: bool) -> Result<()> {
        let desc_type = if is_offer {
            webrtc::peer_connection::sdp::sdp_type::RTCSdpType::Offer
        } else {
            webrtc::peer_connection::sdp::sdp_type::RTCSdpType::Answer
        };

        let mut session_desc = webrtc::peer_connection::sdp::session_description::RTCSessionDescription::default();
        session_desc.sdp_type = desc_type;
        session_desc.sdp = sdp.to_string();

        self.peer_connection.set_remote_description(session_desc).await?;
        Ok(())
    }

    pub async fn create_answer(&self) -> Result<webrtc::peer_connection::sdp::session_description::RTCSessionDescription> {
        let answer = self.peer_connection.create_answer(None).await?;
        self.peer_connection.set_local_description(answer.clone()).await?;
        Ok(answer)
    }
}
