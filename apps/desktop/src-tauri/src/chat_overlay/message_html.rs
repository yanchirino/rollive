use rollive_chat::{ChatMessage, ChatPart};
use rollive_setup::Platform;

const TWITCH_LOGO: &str = r##"<svg class="logo" viewBox="0 0 17.14 20" fill="#a970ff"><path d="M8.21 3.93h1.43v4.28H8.21zm3.93 0h1.43v4.28h-1.43zM3.57 0 0 3.57v12.86h4.28V20l3.58-3.57h2.85L17.14 10V0zm12.14 9.29-2.85 2.85H10l-2.5 2.5v-2.5H4.28V1.43h11.43z"/></svg>"##;
const YOUTUBE_LOGO: &str = r##"<svg class="logo" viewBox="0 0 20 14.1"><path fill="#ff0033" d="M19.58 2.2A2.5 2.5 0 0 0 17.81.43C16.25 0 10 0 10 0S3.75 0 2.19.43A2.5 2.5 0 0 0 .42 2.2C0 3.78 0 7.05 0 7.05s0 3.27.42 4.85a2.5 2.5 0 0 0 1.77 1.77C3.75 14.1 10 14.1 10 14.1s6.25 0 7.81-.43a2.5 2.5 0 0 0 1.77-1.77c.42-1.58.42-4.85.42-4.85s0-3.27-.42-4.85"/><path fill="#fff" d="M8 10.02V4.08l5.23 2.97z"/></svg>"##;
const KICK_LOGO: &str = r##"<svg class="logo" viewBox="0 0 17.78 20" fill="#53fc18"><path d="M0 0h6.67v4.44h2.22V2.22h2.22V0h6.67v6.67h-2.22v2.22h-2.23v2.22h2.23v2.22h2.22V20h-6.67v-2.22H8.89v-2.22H6.67V20H0z"/></svg>"##;

/// One chat message as overlay markup: platform logo, badges, coloured author and the text with
/// its emotes. Everything that came from the platform is escaped.
pub fn message_html(message: &ChatMessage) -> String {
    let badges: String = message
        .badges
        .iter()
        .filter_map(|b| {
            let url = b.image.as_deref()?;
            Some(format!(
                r#"<img class="badge" src="{}" alt="">"#,
                escape(url)
            ))
        })
        .collect();
    let color = message
        .color
        .as_deref()
        .filter(|c| is_hex_color(c))
        .map_or_else(String::new, |c| format!(r#" style="color:{c}""#));
    let parts: String = message.parts.iter().map(part_html).collect();
    format!(
        r#"<span class="author">{logo}{badges}<span class="name"{color}>{name}</span></span><span class="text">{parts}</span>"#,
        logo = logo(message.platform),
        name = escape(&message.author),
    )
}

fn part_html(part: &ChatPart) -> String {
    match part {
        ChatPart::Text { text } => escape(text),
        ChatPart::Emote {
            name,
            url: Some(url),
        } => format!(
            r#"<img class="emote" src="{}" alt="{name}">"#,
            escape(url),
            name = escape(name)
        ),
        ChatPart::Emote { name, url: None } => escape(name),
    }
}

fn logo(platform: Platform) -> &'static str {
    match platform {
        Platform::Twitch => TWITCH_LOGO,
        Platform::Youtube => YOUTUBE_LOGO,
        Platform::Kick => KICK_LOGO,
        Platform::Custom => "",
    }
}

fn is_hex_color(color: &str) -> bool {
    color.len() == 7 && color.starts_with('#') && color[1..].chars().all(|c| c.is_ascii_hexdigit())
}

fn escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            _ => escaped.push(c),
        }
    }
    escaped
}
