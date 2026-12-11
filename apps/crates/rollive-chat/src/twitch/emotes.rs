use crate::chat_part::ChatPart;

const CDN: &str = "https://static-cdn.jtvnw.net/emoticons/v2";

/// Splits a message by the `emotes` tag, `id:start-end,start-end/id:start-end`, whose positions
/// count characters, not bytes.
pub fn parts(text: &str, emotes: Option<&str>) -> Vec<ChatPart> {
    let mut ranges: Vec<(usize, usize, &str)> = emotes
        .unwrap_or_default()
        .split('/')
        .filter_map(|emote| emote.split_once(':'))
        .flat_map(|(id, spans)| {
            spans.split(',').filter_map(move |span| {
                let (start, end) = span.split_once('-')?;
                Some((start.parse().ok()?, end.parse().ok()?, id))
            })
        })
        .collect();
    ranges.sort_unstable();
    let chars: Vec<char> = text.chars().collect();
    let mut parts = Vec::new();
    let mut at = 0;
    for (start, end, id) in ranges {
        if start < at || end >= chars.len() {
            continue;
        }
        if start > at {
            parts.push(ChatPart::text(chars[at..start].iter().collect::<String>()));
        }
        parts.push(ChatPart::Emote {
            name: chars[start..=end].iter().collect(),
            url: Some(format!("{CDN}/{id}/default/dark/1.0")),
        });
        at = end + 1;
    }
    if at < chars.len() {
        parts.push(ChatPart::text(chars[at..].iter().collect::<String>()));
    }
    parts
}
