use rollive_setup::Platform;

/// OAuth endpoints and app credentials for one platform. Client ids come from the build
/// environment because they belong to the distributor, not to the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Provider {
    pub authorize: &'static str,
    /// `None` means the implicit flow: the token comes straight back in the redirect.
    pub token: Option<&'static str>,
    pub scopes: &'static str,
    pub client_id: Option<&'static str>,
    pub client_secret: Option<&'static str>,
}

impl Provider {
    pub fn of(platform: Platform) -> Option<Self> {
        match platform {
            Platform::Twitch => Some(Self {
                authorize: "https://id.twitch.tv/oauth2/authorize",
                token: None,
                scopes: "chat:read chat:edit moderator:manage:banned_users \
                         moderator:manage:chat_messages channel:read:stream_key \
                         channel:manage:broadcast",
                client_id: configured(option_env!("ROLLIVE_TWITCH_CLIENT_ID")),
                client_secret: None,
            }),
            Platform::Youtube => Some(Self {
                authorize: "https://accounts.google.com/o/oauth2/v2/auth",
                token: Some("https://oauth2.googleapis.com/token"),
                scopes: "https://www.googleapis.com/auth/youtube.force-ssl",
                client_id: configured(option_env!("ROLLIVE_YOUTUBE_CLIENT_ID")),
                client_secret: option_env!("ROLLIVE_YOUTUBE_CLIENT_SECRET"),
            }),
            Platform::Kick => Some(Self {
                authorize: "https://id.kick.com/oauth/authorize",
                token: Some("https://id.kick.com/oauth/token"),
                scopes: "user:read chat:write moderation:ban moderation:chat_message:manage \
                         channel:read channel:write streamkey:read",
                client_id: configured(option_env!("ROLLIVE_KICK_CLIENT_ID")),
                client_secret: option_env!("ROLLIVE_KICK_CLIENT_SECRET"),
            }),
            Platform::Custom => None,
        }
    }
}

/// Release builds always define the variables, empty when the secret is missing.
fn configured(value: Option<&'static str>) -> Option<&'static str> {
    value.filter(|value| !value.is_empty())
}
