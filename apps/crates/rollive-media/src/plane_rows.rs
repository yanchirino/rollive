/// One plane's bytes with each row starting `stride` bytes after the previous one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlaneRows<'a> {
    pub data: &'a [u8],
    pub stride: usize,
}
