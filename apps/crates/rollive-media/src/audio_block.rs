/// Interleaved f32 samples with their layout.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AudioBlock {
    pub samples: Vec<f32>,
    pub channels: u16,
    pub sample_rate: u32,
}
