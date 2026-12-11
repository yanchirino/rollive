use rollive_chat::{BadgeRole, ChatKind, ChatMessage};
use rollive_scene::ChatOverlaySettings;

const COMMAND_PREFIX: char = '!';

/// The newest audience lines a chat source shows: plain messages from its platforms, without the
/// channel's own lines or bot commands.
pub fn chat_lines<'a>(
    messages: &'a [ChatMessage],
    settings: &ChatOverlaySettings,
) -> Vec<&'a ChatMessage> {
    let shown: Vec<&ChatMessage> = messages
        .iter()
        .filter(|m| {
            m.kind == ChatKind::Message
                && m.amount.is_none()
                && settings.platforms.contains(&m.platform)
                && !m.badges.iter().any(|b| b.role == BadgeRole::Owner)
                && !m.text().trim_start().starts_with(COMMAND_PREFIX)
        })
        .collect();
    let max = usize::try_from(settings.max_lines).unwrap_or(usize::MAX);
    shown[shown.len().saturating_sub(max)..].to_vec()
}
