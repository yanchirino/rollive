const RESULT_PAGE: &str = include_str!("result_page.html");
const OUTCOME_SLOT: &str = "{outcome}";

/// How a sign-in ended, as the page shown in the browser tells it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignInOutcome {
    Connected,
    Failed,
}

impl SignInOutcome {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Connected => "connected",
            Self::Failed => "failed",
        }
    }

    pub fn page(self) -> String {
        RESULT_PAGE.replace(OUTCOME_SLOT, self.as_str())
    }
}
