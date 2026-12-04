use super::device::Gpu;

/// A persistent mappable buffer receiving one texture whose rows are padded to the copy
/// alignment.
#[derive(Debug)]
pub struct Readback {
    buffer: wgpu::Buffer,
    padded: usize,
    row: usize,
    rows: usize,
}

impl Readback {
    /// Room for `rows` rows holding `row` meaningful bytes each.
    pub fn new(gpu: &Gpu, row: usize, rows: u32) -> Self {
        const ALIGN: u32 = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let padded = u32::try_from(row).unwrap_or(u32::MAX).div_ceil(ALIGN) * ALIGN;
        let buffer = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: u64::from(padded) * u64::from(rows.max(1)),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        Self {
            buffer,
            padded: padded as usize,
            row,
            rows: rows as usize,
        }
    }

    pub fn fits(&self, row: usize, rows: u32) -> bool {
        self.row == row && self.rows == rows as usize
    }

    /// Records copying `texture` into the buffer.
    pub fn copy(&self, encoder: &mut wgpu::CommandEncoder, texture: &wgpu::Texture) {
        encoder.copy_texture_to_buffer(
            texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &self.buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(u32::try_from(self.padded).unwrap_or(u32::MAX)),
                    rows_per_image: None,
                },
            },
            wgpu::Extent3d {
                width: texture.width(),
                height: texture.height(),
                depth_or_array_layers: 1,
            },
        );
    }

    /// Asks for the buffer to be mapped once the submitted copy is done; `done` reports whether
    /// it was.
    pub fn map(&self, done: impl FnOnce(bool) + Send + 'static) {
        self.buffer
            .slice(..)
            .map_async(wgpu::MapMode::Read, move |result| done(result.is_ok()));
    }

    /// Bytes from one row's start to the next.
    pub fn stride(&self) -> usize {
        self.padded
    }

    /// The whole mapped buffer, rows `stride` bytes apart; the buffer stays mapped while it lives.
    pub fn view(&self) -> Option<wgpu::BufferView> {
        self.buffer.slice(..).get_mapped_range().ok()
    }

    /// The tight rows of the mapped buffer.
    pub fn rows(&self) -> Option<Vec<u8>> {
        Some(self.tight(&self.view()?))
    }

    /// The meaningful bytes of `data`, a view of this buffer, with its rows packed tight.
    pub fn tight(&self, data: &[u8]) -> Vec<u8> {
        let mut rows = Vec::with_capacity(self.row * self.rows);
        for line in data.chunks(self.padded).take(self.rows) {
            rows.extend_from_slice(&line[..self.row]);
        }
        rows
    }

    pub fn unmap(&self) {
        self.buffer.unmap();
    }
}
