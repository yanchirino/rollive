use super::device::Gpu;

const UNIFORM_CAPACITY: u64 = 64 * 1024;
const VERTEX_CAPACITY: u64 = 64 * 1024;

/// A persistent buffer that hands out one aligned region per write until the frame is submitted.
/// Writes go through the queue, so regions reused after a submit never race the GPU.
#[derive(Debug)]
pub struct BufferRing {
    gpu: Gpu,
    usage: wgpu::BufferUsages,
    align: u64,
    buffer: wgpu::Buffer,
    cursor: u64,
}

impl BufferRing {
    /// Uniform blocks bound with dynamic offsets.
    pub fn uniforms(gpu: &Gpu) -> Self {
        let align = u64::from(gpu.device.limits().min_uniform_buffer_offset_alignment);
        Self::new(gpu, wgpu::BufferUsages::UNIFORM, align, UNIFORM_CAPACITY)
    }

    pub fn vertices(gpu: &Gpu) -> Self {
        Self::new(
            gpu,
            wgpu::BufferUsages::VERTEX,
            wgpu::COPY_BUFFER_ALIGNMENT,
            VERTEX_CAPACITY,
        )
    }

    fn new(gpu: &Gpu, usage: wgpu::BufferUsages, align: u64, capacity: u64) -> Self {
        let usage = usage | wgpu::BufferUsages::COPY_DST;
        let align = align.max(wgpu::COPY_BUFFER_ALIGNMENT);
        Self {
            buffer: create(gpu, usage, capacity),
            gpu: gpu.clone(),
            usage,
            align,
            cursor: 0,
        }
    }

    /// Writes `data` into a free region; the buffer holding it and the region's offset come back.
    /// A full buffer is replaced by a larger one, which earlier regions keep alive until done.
    pub fn push(&mut self, data: &[u8]) -> (wgpu::Buffer, u64) {
        let len = data.len() as u64;
        let mut start = self.cursor.next_multiple_of(self.align);
        if start + len > self.buffer.size() {
            let capacity = (self.buffer.size() * 2).max(len.next_multiple_of(self.align));
            self.buffer = create(&self.gpu, self.usage, capacity);
            start = 0;
        }
        self.gpu.queue.write_buffer(&self.buffer, start, data);
        self.cursor = start + len;
        (self.buffer.clone(), start)
    }

    /// Starts over once everything written so far has been submitted.
    pub fn rewind(&mut self) {
        self.cursor = 0;
    }
}

fn create(gpu: &Gpu, usage: wgpu::BufferUsages, size: u64) -> wgpu::Buffer {
    gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size,
        usage,
        mapped_at_creation: false,
    })
}
