pub(crate) const LENGTH_BYTES: usize = 4;

fn start_code(data: &[u8], at: usize) -> Option<usize> {
    match data.get(at..at + 4) {
        Some([0, 0, 0, 1]) => Some(4),
        _ => matches!(data.get(at..at + 3), Some([0, 0, 1])).then_some(3),
    }
}

/// Rewrites an Annex B access unit (start codes) with 4-byte NAL lengths, as MP4 stores them;
/// data that does not start with a start code is returned as it is.
pub(crate) fn to_length_prefixed(data: &[u8]) -> Vec<u8> {
    let Some(first) = start_code(data, 0) else {
        return data.to_vec();
    };
    let mut out = Vec::with_capacity(data.len() + LENGTH_BYTES);
    let mut begin = first;
    let mut at = first;
    while at < data.len() {
        if let Some(code) = start_code(data, at) {
            push(&mut out, &data[begin..at]);
            at += code;
            begin = at;
        } else {
            at += 1;
        }
    }
    push(&mut out, &data[begin..]);
    out
}

fn push(out: &mut Vec<u8>, nal: &[u8]) {
    let nal = trim_trailing_zeros(nal);
    if nal.is_empty() {
        return;
    }
    let size = u32::try_from(nal.len()).unwrap_or(u32::MAX);
    out.extend_from_slice(&size.to_be_bytes());
    out.extend_from_slice(nal);
}

fn trim_trailing_zeros(nal: &[u8]) -> &[u8] {
    let end = nal.iter().rposition(|b| *b != 0).map_or(0, |i| i + 1);
    &nal[..end]
}
