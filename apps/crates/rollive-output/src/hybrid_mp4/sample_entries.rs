use std::fs;
use std::sync::atomic::{AtomicU64, Ordering};

use ffmpeg_next::{Dictionary, encoder, format};

use super::box_reader::{child, children};
use super::hybrid_flavor::HybridFlavor;
use crate::error::OutputError;
use crate::libav_formats::{FRAGMENTED, MOVFLAGS};
use crate::stream_spec::StreamSpec;

const INIT_PREFIX: &str = "rollive-init";
const TKHD_SIZE_BYTES: usize = 8;
static NEXT_INIT: AtomicU64 = AtomicU64::new(0);

/// What a track's boxes copy from libav: the sample description (`stsd`, with codec
/// configuration and colour) and the presentation size from `tkhd`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SampleEntry {
    pub stsd: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

/// Lets libav write an empty fragmented header for `specs` and lifts each track's description
/// from it, so codec configuration boxes are always the ones libav itself would write.
pub fn sample_entries(
    specs: &[StreamSpec],
    flavor: HybridFlavor,
) -> Result<Vec<SampleEntry>, OutputError> {
    let id = NEXT_INIT.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!(
        "{INIT_PREFIX}-{}-{id}.{}",
        std::process::id(),
        flavor.libav_format()
    ));
    let written = write_init(&path, specs, flavor);
    let bytes = written.and_then(|()| Ok(fs::read(&path)?));
    let _ = fs::remove_file(&path);
    let bytes = bytes?;
    let moov = children(&bytes)
        .into_iter()
        .find(|(kind, _)| kind == b"moov")
        .map(|(_, b)| b)
        .ok_or(OutputError::Container)?;
    children(&moov[8..])
        .into_iter()
        .filter(|(kind, _)| kind == b"trak")
        .map(|(_, trak)| entry(trak).ok_or(OutputError::Container))
        .collect()
}

fn write_init(
    path: &std::path::Path,
    specs: &[StreamSpec],
    flavor: HybridFlavor,
) -> Result<(), OutputError> {
    let mut output = format::output_as(&path, flavor.libav_format())?;
    for spec in specs {
        let mut stream = output.add_stream(encoder::find(spec.parameters.id()))?;
        stream.set_parameters(spec.parameters.clone());
        stream.set_time_base(spec.time_base);
    }
    let mut options = Dictionary::new();
    options.set(MOVFLAGS, FRAGMENTED);
    output.write_header_with(options)?;
    output.write_trailer()?;
    Ok(())
}

fn entry(trak: &[u8]) -> Option<SampleEntry> {
    let tkhd = child(trak, b"tkhd", 0)?;
    let size = tkhd.get(tkhd.len() - TKHD_SIZE_BYTES..)?;
    let fixed = |b: &[u8]| u32::from_be_bytes([b[0], b[1], b[2], b[3]]) >> 16;
    let stbl = child(child(child(trak, b"mdia", 0)?, b"minf", 0)?, b"stbl", 0)?;
    Some(SampleEntry {
        stsd: child(stbl, b"stsd", 0)?.to_vec(),
        width: fixed(&size[..4]),
        height: fixed(&size[4..]),
    })
}
