use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PeerType {
    Host,
    Client,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignalingMessage {
    #[serde(rename = "type")]
    pub msg_type: String, // "register", "offer", "answer", "ice_candidate"
    
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_id: Option<String>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sender_id: Option<String>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    pub peer_type: Option<PeerType>,
    
    // Can represent SDP strings or ICE candidates
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payload: Option<String>,
}

impl SignalingMessage {
    pub fn register(id: String, peer_type: PeerType) -> Self {
        Self {
            msg_type: "register".into(),
            target_id: None,
            sender_id: Some(id),
            peer_type: Some(peer_type),
            payload: None,
        }
    }
    
    pub fn webrtc_sdp(msg_type: &str, sender: String, target: String, sdp: String) -> Self {
        Self {
            msg_type: msg_type.into(), // "offer" or "answer"
            target_id: Some(target),
            sender_id: Some(sender),
            peer_type: None,
            payload: Some(sdp),
        }
    }
}
