/// A WHIP ingest URL and its optional bearer token (empty sends no `Authorization`).
#[derive(Clone, PartialEq, Eq)]
pub struct WhipEndpoint {
    pub url: String,
    pub token: String,
}

impl std::fmt::Debug for WhipEndpoint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WhipEndpoint")
            .field("url", &self.url)
            .finish_non_exhaustive()
    }
}
