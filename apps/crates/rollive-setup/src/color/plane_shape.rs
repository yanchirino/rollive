/// One plane of an encoder input picture: its size in samples, interleaved channels and bytes per
/// channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlaneShape {
    pub width: u32,
    pub height: u32,
    pub channels: u32,
    pub bytes_per_channel: u32,
}

impl PlaneShape {
    pub fn row_bytes(self) -> usize {
        (self.width * self.channels * self.bytes_per_channel) as usize
    }

    pub fn len(self) -> usize {
        self.row_bytes() * self.height as usize
    }

    pub fn is_empty(self) -> bool {
        self.len() == 0
    }
}
