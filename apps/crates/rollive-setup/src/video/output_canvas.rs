/// Which of the setup's canvases an output carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum OutputCanvas {
    #[default]
    Main,
    Vertical,
}
