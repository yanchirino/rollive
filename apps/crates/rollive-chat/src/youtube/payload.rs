use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Broadcast {
    pub snippet: BroadcastSnippet,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BroadcastSnippet {
    pub live_chat_id: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct Created {
    #[serde(default)]
    pub id: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MessagePage {
    #[serde(default)]
    pub items: Vec<Item>,
    pub next_page_token: Option<String>,
    #[serde(default)]
    pub polling_interval_millis: u64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    pub id: String,
    pub snippet: ItemSnippet,
    pub author_details: Option<Author>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemSnippet {
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default)]
    pub display_message: String,
    pub message_deleted_details: Option<Deleted>,
    pub user_banned_details: Option<Banned>,
    pub super_chat_details: Option<SuperChat>,
    pub super_sticker_details: Option<SuperSticker>,
    pub gift_details: Option<Gift>,
    pub poll_details: Option<Poll>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
#[allow(
    clippy::struct_excessive_bools,
    reason = "mirrors the flags of YouTube's authorDetails"
)]
pub struct Author {
    pub channel_id: String,
    pub display_name: String,
    #[serde(default)]
    pub is_chat_owner: bool,
    #[serde(default)]
    pub is_chat_moderator: bool,
    #[serde(default)]
    pub is_chat_sponsor: bool,
    #[serde(default)]
    pub is_verified: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Deleted {
    pub deleted_message_id: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Banned {
    pub banned_user_details: Author,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SuperSticker {
    pub amount_display_string: String,
    pub super_sticker_metadata: Option<StickerMetadata>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StickerMetadata {
    #[serde(default)]
    pub alt_text: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SuperChat {
    pub amount_display_string: String,
    #[serde(default)]
    pub user_comment: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Gift {
    pub gift_name: String,
    /// Omitted unless the gift is part of a combo.
    pub combo_count: Option<u32>,
}

#[derive(Debug, Deserialize)]
pub struct Poll {
    pub metadata: PollMetadata,
    #[serde(default)]
    pub status: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PollMetadata {
    pub question_text: String,
    #[serde(default)]
    pub options: Vec<PollOption>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PollOption {
    pub option_text: String,
    #[serde(default)]
    pub tally: String,
}
