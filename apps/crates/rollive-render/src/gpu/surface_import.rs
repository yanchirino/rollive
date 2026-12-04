#![allow(unsafe_code)]

use objc2_metal::{
    MTLDevice, MTLPixelFormat, MTLStorageMode, MTLTextureDescriptor, MTLTextureType,
    MTLTextureUsage,
};
use rollive_media::NativeSurface;
use wgpu::hal::api::Metal;

use super::device::Gpu;
use super::upload::extent;

/// Plane `plane` of `surface` as a texture of `size`, `format` and `usage` sharing its memory.
/// The surface stays retained until the GPU no longer uses the texture. `None` off Metal or when
/// Metal rejects the surface.
pub fn import_plane(
    gpu: &Gpu,
    surface: &NativeSurface,
    plane: usize,
    size: (u32, u32),
    format: wgpu::TextureFormat,
    usage: wgpu::TextureUsages,
) -> Option<wgpu::Texture> {
    let NativeSurface::IoSurface(buffer) = surface;
    let pixel_format = metal_format(format)?;
    let limit = gpu.device.limits().max_texture_dimension_2d;
    if size.0 == 0 || size.1 == 0 || size.0 > limit || size.1 > limit {
        return None;
    }
    let desc = wgpu::TextureDescriptor {
        label: None,
        size: extent(size.0, size.1, 1),
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
    };
    let drawn = usage.contains(wgpu::TextureUsages::RENDER_ATTACHMENT);
    let (metal_usage, initial) = if drawn {
        (
            MTLTextureUsage::RenderTarget,
            wgpu::TextureUses::COLOR_TARGET,
        )
    } else {
        (MTLTextureUsage::ShaderRead, wgpu::TextureUses::RESOURCE)
    };
    let metal = MTLTextureDescriptor::new();
    // SAFETY: plain property writes on a descriptor this function owns.
    unsafe {
        metal.setWidth(size.0 as usize);
        metal.setHeight(size.1 as usize);
        metal.setPixelFormat(pixel_format);
        metal.setTextureType(MTLTextureType::Type2D);
        metal.setUsage(metal_usage);
        metal.setStorageMode(MTLStorageMode::Managed);
    }
    let keep = surface.clone();
    // SAFETY: the Metal texture shares the IOSurface, which `keep` retains until wgpu drops the
    // texture after its last use on the GPU; its size and format match `desc`.
    unsafe {
        let hal_texture = {
            let device = gpu.device.as_hal::<Metal>()?;
            let raw = device
                .raw_device()
                .newTextureWithDescriptor_iosurface_plane(&metal, buffer.io_surface(), plane)?;
            <Metal as wgpu::hal::Api>::Device::texture_from_raw(
                raw,
                format,
                MTLTextureType::Type2D,
                1,
                1,
                wgpu::hal::CopyExtent {
                    width: size.0,
                    height: size.1,
                    depth: 1,
                },
                Some(Box::new(move || drop(keep))),
            )
        };
        Some(
            gpu.device
                .create_texture_from_hal::<Metal>(hal_texture, &desc, initial),
        )
    }
}

fn metal_format(format: wgpu::TextureFormat) -> Option<MTLPixelFormat> {
    match format {
        wgpu::TextureFormat::Rgba8Unorm => Some(MTLPixelFormat::RGBA8Unorm),
        wgpu::TextureFormat::Bgra8Unorm => Some(MTLPixelFormat::BGRA8Unorm),
        wgpu::TextureFormat::R8Unorm => Some(MTLPixelFormat::R8Unorm),
        wgpu::TextureFormat::Rg8Unorm => Some(MTLPixelFormat::RG8Unorm),
        wgpu::TextureFormat::R8Uint => Some(MTLPixelFormat::R8Uint),
        wgpu::TextureFormat::Rg8Uint => Some(MTLPixelFormat::RG8Uint),
        wgpu::TextureFormat::R16Uint => Some(MTLPixelFormat::R16Uint),
        wgpu::TextureFormat::Rg16Uint => Some(MTLPixelFormat::RG16Uint),
        wgpu::TextureFormat::Rgba16Float => Some(MTLPixelFormat::RGBA16Float),
        _ => None,
    }
}
