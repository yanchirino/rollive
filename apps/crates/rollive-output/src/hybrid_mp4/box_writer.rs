/// Big-endian ISO BMFF box builder; `begin` returns the start that `end` back-fills the size of.
#[derive(Debug, Default)]
pub(crate) struct BoxWriter {
    pub bytes: Vec<u8>,
}

impl BoxWriter {
    pub fn begin(&mut self, kind: [u8; 4]) -> usize {
        let start = self.bytes.len();
        self.u32(0);
        self.bytes.extend_from_slice(&kind);
        start
    }

    /// A full box: header plus version and 24-bit flags.
    pub fn begin_full(&mut self, kind: [u8; 4], version: u8, flags: u32) -> usize {
        let start = self.begin(kind);
        self.u32((u32::from(version) << 24) | (flags & 0x00ff_ffff));
        start
    }

    pub fn end(&mut self, start: usize) {
        let size = u32::try_from(self.bytes.len() - start).unwrap_or(u32::MAX);
        self.bytes[start..start + 4].copy_from_slice(&size.to_be_bytes());
    }

    pub fn u8(&mut self, value: u8) {
        self.bytes.push(value);
    }

    pub fn u16(&mut self, value: u16) {
        self.bytes.extend_from_slice(&value.to_be_bytes());
    }

    pub fn u32(&mut self, value: u32) {
        self.bytes.extend_from_slice(&value.to_be_bytes());
    }

    pub fn i32(&mut self, value: i32) {
        self.bytes.extend_from_slice(&value.to_be_bytes());
    }

    pub fn u64(&mut self, value: u64) {
        self.bytes.extend_from_slice(&value.to_be_bytes());
    }

    pub fn bytes(&mut self, value: &[u8]) {
        self.bytes.extend_from_slice(value);
    }

    pub fn zeros(&mut self, count: usize) {
        self.bytes.resize(self.bytes.len() + count, 0);
    }

    pub fn len(&self) -> usize {
        self.bytes.len()
    }
}
