use crate::chat_part::ChatPart;

/// Splits YouTube's own emojis, sent as `:face-blue-smiling:` or `:_member:`, into emotes shown
/// by name: the official API gives no image for them.
pub fn parts(text: &str) -> Vec<ChatPart> {
    let mut parts = Vec::new();
    let mut plain = String::new();
    let mut rest = text;
    while let Some(start) = rest.find(':') {
        let after = &rest[start + 1..];
        let code = after
            .find(':')
            .map(|end| &after[..end])
            .filter(|code| is_shortcode(code));
        let Some(code) = code else {
            plain.push_str(&rest[..=start]);
            rest = after;
            continue;
        };
        plain.push_str(&rest[..start]);
        if !plain.is_empty() {
            parts.push(ChatPart::text(std::mem::take(&mut plain)));
        }
        parts.push(ChatPart::Emote {
            name: code.replace(['-', '_'], " ").trim().to_string(),
            url: None,
        });
        rest = &after[code.len() + 1..];
    }
    plain.push_str(rest);
    if !plain.is_empty() {
        parts.push(ChatPart::text(plain));
    }
    parts
}

fn is_shortcode(code: &str) -> bool {
    code.chars().any(|c| c.is_ascii_alphabetic())
        && code
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}
