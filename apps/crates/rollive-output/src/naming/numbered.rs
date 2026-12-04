/// `base` with copy number `n` from 2 on: ` (n)`, or `_n` when spaces are not allowed.
pub(crate) fn numbered(base: &str, n: u32, allow_spaces: bool) -> String {
    match (n, allow_spaces) {
        (0 | 1, _) => base.to_string(),
        (_, true) => format!("{base} ({n})"),
        (_, false) => format!("{base}_{n}"),
    }
}
