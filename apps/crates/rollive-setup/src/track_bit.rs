/// Whether bit `track` of `mask` is set.
pub const fn track_bit(mask: u8, track: usize) -> bool {
    mask & (1 << track) != 0
}
