const MDAT: &[u8; 4] = b"mdat";
const LARGE_SIZE: u32 = 1;

/// The `mdat` header that replaces the 16-byte placeholder so the box covers `data_size` bytes;
/// past 4 GiB it carries the 64-bit size.
pub fn mdat_header(data_size: u64) -> Vec<u8> {
    let mut header = Vec::with_capacity(16);
    if let Ok(size) = u32::try_from(data_size) {
        header.extend_from_slice(&size.to_be_bytes());
        header.extend_from_slice(MDAT);
    } else {
        header.extend_from_slice(&LARGE_SIZE.to_be_bytes());
        header.extend_from_slice(MDAT);
        header.extend_from_slice(&data_size.to_be_bytes());
    }
    header
}
