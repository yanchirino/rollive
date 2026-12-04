use rollive_scene::BrowserSettings;

use super::browser_action::BrowserAction;

/// The lifecycle of one browser source's page: open while wanted, closed while hidden when it
/// shuts down then, opened again with new settings, reloaded on activation when asked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrowserSlot {
    settings: BrowserSettings,
    open: bool,
    active: bool,
}

impl BrowserSlot {
    pub fn new(settings: BrowserSettings) -> Self {
        Self {
            settings,
            open: false,
            active: false,
        }
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn settings(&self) -> &BrowserSettings {
        &self.settings
    }

    pub fn sync(
        &mut self,
        settings: &BrowserSettings,
        active: bool,
        showing: bool,
    ) -> Vec<BrowserAction> {
        let mut actions = Vec::new();
        if *settings != self.settings {
            self.settings = settings.clone();
            if self.open {
                actions.push(BrowserAction::Close);
                self.open = false;
            }
        }
        let wanted = !self.settings.shutdown_when_hidden || showing;
        let became_active = active && !self.active;
        self.active = active;
        match (wanted, self.open) {
            (true, false) => {
                actions.push(BrowserAction::Open(self.settings.clone()));
                self.open = true;
            }
            (false, true) => {
                actions.push(BrowserAction::Close);
                self.open = false;
            }
            (true, true) if became_active && self.settings.refresh_when_active => {
                actions.push(BrowserAction::Reload);
            }
            _ => {}
        }
        actions
    }
}
