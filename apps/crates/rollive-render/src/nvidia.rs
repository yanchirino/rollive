/// Whether the NVIDIA Video Effects SDK is installed; it is never bundled and only exists on
/// Windows with an RTX card.
pub fn nvidia_video_available() -> bool {
    #[cfg(windows)]
    {
        const SDK_DIR: &str = "NV_VIDEO_EFFECTS_PATH";
        const PROGRAM_FILES: &str = "ProgramFiles";
        const DEFAULT_DIR: &str = r"NVIDIA Corporation\NVIDIA Video Effects";
        const LIBRARY: &str = "NVVideoEffects.dll";
        std::env::var_os(SDK_DIR)
            .map(std::path::PathBuf::from)
            .or_else(|| {
                std::env::var_os(PROGRAM_FILES)
                    .map(|dir| std::path::PathBuf::from(dir).join(DEFAULT_DIR))
            })
            .is_some_and(|dir| dir.join(LIBRARY).is_file())
    }
    #[cfg(not(windows))]
    {
        false
    }
}
