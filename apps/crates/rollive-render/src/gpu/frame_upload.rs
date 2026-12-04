use std::collections::HashMap;

use rollive_media::{PixelFormat, VideoFrame, chroma_size};
use rollive_scene::SourceId;

use super::device::Gpu;
use super::format::{CANVAS_FORMAT, WIDE_CANVAS_FORMAT};
use super::frame_convert::FrameConvert;
use super::texture_slot::TextureSlot;
use super::upload::{extent, write};

/// Brings captured frames of any pixel format into source textures on the GPU: system surfaces
/// are sampled in place, other layouts go through per-source staging planes.
#[derive(Debug, Default)]
pub struct FrameUpload {
    convert: Option<FrameConvert>,
    staging: HashMap<SourceId, Vec<wgpu::Texture>>,
}

impl FrameUpload {
    /// Format of the source texture holding frames of `format`: half floats keep their range.
    pub fn slot_format(format: PixelFormat) -> wgpu::TextureFormat {
        match format {
            PixelFormat::Rgba16Float => WIDE_CANVAS_FORMAT,
            PixelFormat::Rgba8 | PixelFormat::Bgra8 | PixelFormat::Nv12 => CANVAS_FORMAT,
        }
    }

    pub fn slot_usage() -> wgpu::TextureUsages {
        wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_DST
            | wgpu::TextureUsages::COPY_SRC
            | wgpu::TextureUsages::RENDER_ATTACHMENT
    }

    /// Records filling `target`, a texture of [`Self::slot_format`] and the frame's size, with
    /// `frame`. A frame whose pixels cannot be read leaves `target` as it was.
    pub fn fill(
        &mut self,
        gpu: &Gpu,
        encoder: &mut wgpu::CommandEncoder,
        source: SourceId,
        frame: &VideoFrame,
        target: &TextureSlot,
    ) {
        let size = (frame.width, frame.height);
        let planes = if let Some(planes) = native_planes(gpu, frame) {
            planes
        } else {
            let Some(bytes) = frame.bytes() else {
                return;
            };
            if bytes.len() < frame.format.byte_len(size.0, size.1) {
                return;
            }
            if let PixelFormat::Rgba8 | PixelFormat::Rgba16Float = frame.format {
                write(gpu, &target.texture, size, &bytes);
                return;
            }
            self.staged(gpu, source, frame.format, size, &bytes)
        };
        let convert = self.convert.get_or_insert_with(|| FrameConvert::new(gpu));
        match (frame.format, planes.as_slice()) {
            (PixelFormat::Rgba8 | PixelFormat::Rgba16Float, [plane]) => {
                encoder.copy_texture_to_texture(
                    plane.as_image_copy(),
                    target.texture.as_image_copy(),
                    extent(size.0, size.1, 1),
                );
            }
            (PixelFormat::Bgra8, [plane]) => {
                convert.packed(gpu, encoder, plane, &target.view(true));
            }
            (PixelFormat::Nv12, [luma, chroma]) => {
                convert.nv12(gpu, encoder, luma, chroma, &target.view(true));
            }
            _ => {}
        }
    }

    /// Drops the staging planes of sources `keep` rejects.
    pub fn retain(&mut self, keep: impl Fn(SourceId) -> bool) {
        self.staging.retain(|id, _| keep(*id));
    }

    /// `source`'s staging planes for `format` holding `bytes`, written before the frame's
    /// commands run.
    fn staged(
        &mut self,
        gpu: &Gpu,
        source: SourceId,
        format: PixelFormat,
        size: (u32, u32),
        bytes: &[u8],
    ) -> Vec<wgpu::Texture> {
        let layout = planes(format, size);
        let fits = |held: &Vec<wgpu::Texture>| {
            held.len() == layout.len()
                && held.iter().zip(&layout).all(|(texture, (format, size))| {
                    texture.format() == *format && (texture.width(), texture.height()) == *size
                })
        };
        let held = self.staging.entry(source).or_default();
        if !fits(held) {
            *held = layout
                .iter()
                .map(|(format, size)| staging_texture(gpu, *format, *size))
                .collect();
        }
        let mut rest = bytes;
        for texture in held.iter() {
            let size = (texture.width(), texture.height());
            let texel = texture.format().block_copy_size(None).unwrap_or(0) as usize;
            let (plane, after) =
                rest.split_at((texel * size.0 as usize * size.1 as usize).min(rest.len()));
            write(gpu, texture, size, plane);
            rest = after;
        }
        held.clone()
    }
}

/// The texture format and size of each plane of a `format` frame of `size`.
fn planes(format: PixelFormat, size: (u32, u32)) -> Vec<(wgpu::TextureFormat, (u32, u32))> {
    match format {
        PixelFormat::Rgba8 => vec![(wgpu::TextureFormat::Rgba8Unorm, size)],
        PixelFormat::Bgra8 => vec![(wgpu::TextureFormat::Bgra8Unorm, size)],
        PixelFormat::Rgba16Float => vec![(wgpu::TextureFormat::Rgba16Float, size)],
        PixelFormat::Nv12 => vec![
            (wgpu::TextureFormat::R8Unorm, size),
            (wgpu::TextureFormat::Rg8Unorm, chroma_size(size.0, size.1)),
        ],
    }
}

fn staging_texture(gpu: &Gpu, format: wgpu::TextureFormat, size: (u32, u32)) -> wgpu::Texture {
    gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: extent(size.0, size.1, 1),
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    })
}

/// The frame's planes imported from its system surface, when it has one the GPU accepts.
#[cfg(target_os = "macos")]
fn native_planes(gpu: &Gpu, frame: &VideoFrame) -> Option<Vec<wgpu::Texture>> {
    let rollive_media::FramePixels::Native(surface) = &frame.pixels else {
        return None;
    };
    (0..)
        .zip(planes(frame.format, (frame.width, frame.height)))
        .map(|(plane, (format, size))| {
            super::surface_import::import_plane(
                gpu,
                surface,
                plane,
                size,
                format,
                wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_SRC,
            )
        })
        .collect()
}

#[cfg(not(target_os = "macos"))]
fn native_planes(_gpu: &Gpu, _frame: &VideoFrame) -> Option<Vec<wgpu::Texture>> {
    None
}
