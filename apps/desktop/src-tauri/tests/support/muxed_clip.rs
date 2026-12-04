use std::path::Path;

use ffmpeg_next::{codec, encoder, format};

use super::media_files;

/// The 1 s test video with the 0.5 s square wave as its sound, in one file.
pub fn muxed(path: &Path) {
    let dir = tempfile::tempdir().unwrap();
    let video = dir.path().join("video.y4m");
    let sound = dir.path().join("sound.wav");
    media_files::video(&video);
    media_files::sound(&sound);
    ffmpeg_next::init().unwrap();
    let mut inputs = [
        format::input(&video).unwrap(),
        format::input(&sound).unwrap(),
    ];
    let mut output = format::output(&path).unwrap();
    for input in &inputs {
        let stream = input.streams().next().unwrap();
        let mut copy = output.add_stream(encoder::find(codec::Id::None)).unwrap();
        copy.set_parameters(stream.parameters());
        copy.set_time_base(stream.time_base());
    }
    output.write_header().unwrap();
    for (index, input) in inputs.iter_mut().enumerate() {
        let to = output.stream(index).unwrap().time_base();
        for (stream, mut packet) in input.packets() {
            packet.rescale_ts(stream.time_base(), to);
            packet.set_stream(index);
            packet.set_position(-1);
            packet.write_interleaved(&mut output).unwrap();
        }
    }
    output.write_trailer().unwrap();
}
