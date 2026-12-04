/// Whether the NVIDIA Audio Effects SDK is installed; it is never bundled and only exists on
/// Windows with an RTX card.
pub fn nvidia_audio_available() -> bool {
    #[cfg(windows)]
    {
        const SDK_DIR: &str = "NVAFX_SDK_DIR";
        const DEFAULT_DIR: &str = r"C:\Program Files\NVIDIA Corporation\NVIDIA Audio Effects SDK";
        std::env::var_os(SDK_DIR)
            .map_or_else(
                || std::path::PathBuf::from(DEFAULT_DIR),
                std::path::PathBuf::from,
            )
            .is_dir()
    }
    #[cfg(not(windows))]
    {
        false
    }
}
