use rollive_setup::OutputCanvas;

use super::switch_step::SwitchStep;

/// Where each canvas's switch stands this frame; `None` for a canvas showing one scene.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SwitchSteps {
    pub main: Option<SwitchStep>,
    pub vertical: Option<SwitchStep>,
}

impl SwitchSteps {
    pub fn get(&self, canvas: OutputCanvas) -> Option<&SwitchStep> {
        match canvas {
            OutputCanvas::Main => self.main.as_ref(),
            OutputCanvas::Vertical => self.vertical.as_ref(),
        }
    }

    pub fn is_running(&self) -> bool {
        self.main.is_some() || self.vertical.is_some()
    }
}
