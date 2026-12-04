use std::path::Path;

use crate::error::ContentError;

const UTF16_BOM: [u8; 2] = [0xff, 0xfe];
const UTF8_BOM: &str = "\u{feff}";
const NEWLINE: char = '\n';
const CARRIAGE_RETURN: char = '\r';

/// The text of a UTF-8 or UTF-16 (with byte order mark) file without carriage returns; with
/// `last_lines`, only what follows the newline that precedes the last `last_lines` lines, a
/// trailing newline counting as one.
pub fn read_text_file(path: &Path, last_lines: Option<u32>) -> Result<String, ContentError> {
    let bytes = std::fs::read(path)?;
    let text = if bytes.starts_with(&UTF16_BOM) {
        let units: Vec<u16> = bytes[UTF16_BOM.len()..]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| u16::from_le_bytes(*pair))
            .collect();
        String::from_utf16_lossy(&units)
    } else {
        String::from_utf8_lossy(&bytes)
            .trim_start_matches(UTF8_BOM)
            .to_owned()
    };
    let text: String = text.chars().filter(|c| *c != CARRIAGE_RETURN).collect();
    let Some(lines) = last_lines else {
        return Ok(text);
    };
    let wanted = usize::try_from(lines).unwrap_or(usize::MAX);
    let start = text
        .rmatch_indices(NEWLINE)
        .nth(wanted)
        .map_or(0, |(at, _)| at + 1);
    Ok(text[start..].to_owned())
}
