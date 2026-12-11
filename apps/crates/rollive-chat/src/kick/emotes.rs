use crate::chat_part::ChatPart;

const OPEN: &str = "[emote:";
const CDN: &str = "https://files.kick.com/emotes";

/// Splits `[emote:id:name]` tokens out of a Kick message.
pub fn parts(content: &str) -> Vec<ChatPart> {
    let mut parts = Vec::new();
    let mut rest = content;
    while let Some(start) = rest.find(OPEN) {
        let token = &rest[start + OPEN.len()..];
        let Some((id, name)) = token
            .split_once(']')
            .and_then(|(inner, _)| inner.split_once(':'))
            .filter(|(id, _)| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()))
        else {
            parts.push(ChatPart::text(&rest[..start + OPEN.len()]));
            rest = token;
            continue;
        };
        if start > 0 {
            parts.push(ChatPart::text(&rest[..start]));
        }
        parts.push(ChatPart::Emote {
            name: name.to_string(),
            url: Some(format!("{CDN}/{id}/fullsize")),
        });
        rest = &token[id.len() + name.len() + 2..];
    }
    if !rest.is_empty() {
        parts.push(ChatPart::text(rest));
    }
    merge(parts)
}

/// Joins neighbouring text left split by brackets that were not emotes.
fn merge(parts: Vec<ChatPart>) -> Vec<ChatPart> {
    let mut merged: Vec<ChatPart> = Vec::with_capacity(parts.len());
    for part in parts {
        match (merged.last_mut(), part) {
            (Some(ChatPart::Text { text }), ChatPart::Text { text: next }) => text.push_str(&next),
            (_, part) => merged.push(part),
        }
    }
    merged
}
