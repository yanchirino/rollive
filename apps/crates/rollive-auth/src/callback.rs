use url::Url;

/// What the provider sent back to the loopback redirect.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Callback {
    pub state: String,
    pub code: Option<String>,
    pub access_token: Option<String>,
    pub error: Option<String>,
}

impl Callback {
    /// Parses the request target (`/path?query`); `None` when it carries no code, token or error.
    pub fn from_target(target: &str) -> Option<Self> {
        let url = Url::parse(&format!("http://localhost{target}")).ok()?;
        let mut callback = Self::default();
        for (key, value) in url.query_pairs() {
            match key.as_ref() {
                "state" => callback.state = value.into_owned(),
                "code" => callback.code = Some(value.into_owned()),
                "access_token" => callback.access_token = Some(value.into_owned()),
                "error" => callback.error = Some(value.into_owned()),
                _ => {}
            }
        }
        (callback.code.is_some() || callback.access_token.is_some() || callback.error.is_some())
            .then_some(callback)
    }
}
