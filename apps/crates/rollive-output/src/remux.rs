use std::fs;
use std::path::{Path, PathBuf};

use ffmpeg_next::{Dictionary, codec, format, media};

use crate::error::OutputError;
use crate::libav_formats::{FASTSTART, MOVFLAGS};
use crate::paths::{final_path, is_in_progress};

/// Container comment that tags files rebuilt from an interrupted recording.
pub(crate) const RECOVERED_TAG: &str = "rollive:recovered";
pub(crate) const COMMENT_KEY: &str = "comment";

/// Copies streams from `src` into `dst` with the index up front, tagged as recovered; no
/// re-encoding.
fn remux(src: &Path, dst: &Path) -> Result<(), OutputError> {
    let mut input = format::input(src)?;
    let mut output = format::output(dst)?;
    let mut map = Vec::new();
    let mut next = 0;
    for stream in input.streams() {
        let kind = stream.parameters().medium();
        if matches!(kind, media::Type::Video | media::Type::Audio) {
            let mut out = output.add_stream(codec::encoder::find(codec::Id::None))?;
            out.set_parameters(stream.parameters());
            out.set_metadata(stream.metadata().to_owned());
            map.push(Some(next));
            next += 1;
        } else {
            map.push(None);
        }
    }
    let mut metadata = Dictionary::new();
    metadata.set(COMMENT_KEY, RECOVERED_TAG);
    output.set_metadata(metadata);
    let mut options = Dictionary::new();
    options.set(MOVFLAGS, FASTSTART);
    output.write_header_with(options)?;
    for (stream, mut packet) in input.packets() {
        let Some(Some(out_index)) = map.get(stream.index()).copied() else {
            continue;
        };
        let out_base = output
            .stream(out_index)
            .map_or(stream.time_base(), |s| s.time_base());
        packet.rescale_ts(stream.time_base(), out_base);
        packet.set_position(-1);
        packet.set_stream(out_index);
        packet.write_interleaved(&mut output)?;
    }
    output.write_trailer()?;
    Ok(())
}

/// Turns every interrupted recording in `dir` into a finished file of its container; returns the
/// recovered files.
pub fn recover(dir: &Path) -> Result<Vec<PathBuf>, OutputError> {
    let mut recovered = Vec::new();
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if is_in_progress(&path) {
            let target = final_path(&path);
            remux(&path, &target)?;
            fs::remove_file(&path)?;
            recovered.push(target);
        }
    }
    Ok(recovered)
}
