#[derive(Debug, thiserror::Error)]
pub enum GpuError {
    #[error("no GPU adapter: {0}")]
    Adapter(#[from] wgpu::RequestAdapterError),
    #[error("GPU device: {0}")]
    Device(#[from] wgpu::RequestDeviceError),
    #[error("surface not supported by the adapter")]
    Unsupported,
    #[error("surface: {0}")]
    Surface(#[from] wgpu::CreateSurfaceError),
}
