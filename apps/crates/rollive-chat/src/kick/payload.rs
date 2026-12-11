use serde::Deserialize;

/// A Pusher frame; event `data` is itself JSON encoded as a string, protocol errors send an
/// object.
#[derive(Debug, Deserialize)]
pub struct Frame {
    pub event: String,
    #[serde(default)]
    pub data: serde_json::Value,
}

impl Frame {
    pub fn text(&self) -> &str {
        self.data.as_str().unwrap_or_default()
    }
}

#[derive(Debug, Deserialize)]
pub struct ChatMessageData {
    pub id: String,
    pub content: String,
    pub sender: Sender,
}

#[derive(Debug, Deserialize)]
pub struct Sender {
    pub id: u64,
    pub username: String,
    #[serde(default)]
    pub identity: Identity,
}

#[derive(Debug, Default, Deserialize)]
pub struct Identity {
    pub color: Option<String>,
    #[serde(default)]
    pub badges: Vec<KickBadge>,
}

#[derive(Debug, Deserialize)]
pub struct KickBadge {
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default)]
    pub text: String,
}

#[derive(Debug, Deserialize)]
pub struct DeletedData {
    pub message: MessageRef,
}

#[derive(Debug, Deserialize)]
pub struct MessageRef {
    pub id: String,
}

#[derive(Debug, Deserialize)]
pub struct BannedData {
    pub user: UserRef,
}

#[derive(Debug, Deserialize)]
pub struct UserRef {
    pub username: String,
}

#[derive(Debug, Deserialize)]
pub struct SubscriptionData {
    pub username: String,
    #[serde(default)]
    pub months: u32,
}

#[derive(Debug, Deserialize)]
pub struct KicksGiftedData {
    #[serde(default)]
    pub message: String,
    pub sender: GiftSender,
    pub gift: Gift,
}

#[derive(Debug, Deserialize)]
pub struct GiftSender {
    pub id: u64,
    pub username: String,
}

#[derive(Debug, Deserialize)]
pub struct Gift {
    pub amount: u64,
}

#[derive(Debug, Deserialize)]
pub struct Channel {
    pub id: u64,
    pub chatroom: Chatroom,
}

#[derive(Debug, Deserialize)]
pub struct Chatroom {
    pub id: u64,
}

#[derive(Debug, Deserialize)]
pub struct PublicChannel {
    pub broadcaster_user_id: u64,
}
