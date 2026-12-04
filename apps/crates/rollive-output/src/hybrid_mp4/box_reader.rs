const HEADER: usize = 8;
const LARGE_HEADER: usize = 16;

/// The boxes directly inside `data` as `(kind, whole box)`; stops at the first malformed size.
pub fn children(data: &[u8]) -> Vec<([u8; 4], &[u8])> {
    let mut found = Vec::new();
    let mut at = 0;
    while at + HEADER <= data.len() {
        let size = u32::from_be_bytes([data[at], data[at + 1], data[at + 2], data[at + 3]]);
        let kind = [data[at + 4], data[at + 5], data[at + 6], data[at + 7]];
        let size = match size {
            0 => data.len() - at,
            1 if at + LARGE_HEADER <= data.len() => {
                let mut large = [0; 8];
                large.copy_from_slice(&data[at + HEADER..at + LARGE_HEADER]);
                usize::try_from(u64::from_be_bytes(large)).unwrap_or(usize::MAX)
            }
            size => size as usize,
        };
        if size < HEADER || at + size > data.len() {
            break;
        }
        found.push((kind, &data[at..at + size]));
        at += size;
    }
    found
}

/// The first child of a box (`parent` includes its header) of `kind`, skipping `skip` bytes of
/// fields before the children start.
pub fn child<'a>(parent: &'a [u8], kind: &[u8; 4], skip: usize) -> Option<&'a [u8]> {
    let body = parent.get(HEADER + skip..)?;
    children(body)
        .into_iter()
        .find(|(k, _)| k == kind)
        .map(|(_, b)| b)
}
