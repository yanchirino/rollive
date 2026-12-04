use rollive_render::{Compositor, Gpu, Present};

use super::present_mode::present_mode;

/// Configures `surface` at `size` with its default format, blending with what lies beneath.
/// Presenting never waits for vsync, so the encoders keep their cadence.
pub fn configure_surface(
    surface: &wgpu::Surface<'_>,
    gpu: &Gpu,
    size: (u32, u32),
) -> Option<wgpu::SurfaceConfiguration> {
    let mut config = surface.get_default_config(&gpu.adapter, size.0.max(1), size.1.max(1))?;
    config.alpha_mode = wgpu::CompositeAlphaMode::Auto;
    config.present_mode = present_mode(&surface.get_capabilities(&gpu.adapter).present_modes);
    config.desired_maximum_frame_latency = 1;
    surface.configure(&gpu.device, &config);
    Some(config)
}

/// Draws `layers` on the surface's next texture; when there is none the surface is configured
/// again and `false` comes back.
pub fn present_surface(
    compositor: &mut Compositor,
    surface: &wgpu::Surface<'_>,
    config: &wgpu::SurfaceConfiguration,
    layers: &[Present],
) -> bool {
    let (wgpu::CurrentSurfaceTexture::Success(texture)
    | wgpu::CurrentSurfaceTexture::Suboptimal(texture)) = surface.get_current_texture()
    else {
        surface.configure(&compositor.gpu().device, config);
        return false;
    };
    let view = texture
        .texture
        .create_view(&wgpu::TextureViewDescriptor::default());
    #[allow(clippy::cast_precision_loss)]
    let target = (config.width as f32, config.height as f32);
    compositor.present(&view, config.format, target, layers);
    compositor.gpu().queue.present(texture);
    true
}
