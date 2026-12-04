use super::device::Gpu;

/// The command encoder every pass of a frame records into, submitted once when the frame ends.
#[derive(Debug)]
pub struct FrameEncoder {
    gpu: Gpu,
    encoder: Option<wgpu::CommandEncoder>,
}

impl FrameEncoder {
    pub fn new(gpu: &Gpu) -> Self {
        Self {
            gpu: gpu.clone(),
            encoder: None,
        }
    }

    pub fn encoder(&mut self) -> &mut wgpu::CommandEncoder {
        self.encoder.get_or_insert_with(|| {
            self.gpu
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor::default())
        })
    }

    /// Submits what was recorded since the last submit, if anything.
    pub fn submit(&mut self) {
        if let Some(encoder) = self.encoder.take() {
            self.gpu.queue.submit([encoder.finish()]);
        }
    }
}
