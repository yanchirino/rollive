use ffmpeg_next::format::Pixel;
use ffmpeg_next::{ChannelLayout, Packet, Rational, codec, encoder, frame};

pub fn encode_vp8(width: u32, height: u32) -> Vec<Vec<u8>> {
    ffmpeg_next::init().unwrap();
    let codec = encoder::find_by_name("libvpx").unwrap();
    let mut video = codec::context::Context::new_with_codec(codec)
        .encoder()
        .video()
        .unwrap();
    video.set_width(width);
    video.set_height(height);
    video.set_format(Pixel::YUV420P);
    video.set_time_base(Rational(1, 30));
    let mut video = video.open_as(codec).unwrap();
    let mut packets = Vec::new();
    for pts in 0..3 {
        let mut picture = frame::Video::new(Pixel::YUV420P, width, height);
        for plane in 0..3 {
            picture.data_mut(plane).fill(128);
        }
        picture.set_pts(Some(pts));
        video.send_frame(&picture).unwrap();
        drain(&mut |p| video.receive_packet(p).is_ok(), &mut packets);
    }
    video.send_eof().unwrap();
    drain(&mut |p| video.receive_packet(p).is_ok(), &mut packets);
    packets
}

pub fn encode_opus() -> Vec<Vec<u8>> {
    let codec = encoder::find(codec::Id::OPUS).unwrap();
    let mut audio = codec::context::Context::new_with_codec(codec)
        .encoder()
        .audio()
        .unwrap();
    audio.set_rate(48_000);
    audio.set_channel_layout(ChannelLayout::STEREO);
    let format = codec.audio().unwrap().formats().unwrap().next().unwrap();
    audio.set_format(format);
    audio.set_time_base(Rational(1, 48_000));
    let mut audio = audio.open_as(codec).unwrap();
    let mut packets = Vec::new();
    for i in 0..5 {
        let mut chunk =
            frame::Audio::new(format, audio.frame_size() as usize, ChannelLayout::STEREO);
        chunk.set_rate(48_000);
        for plane in 0..chunk.planes() {
            chunk.data_mut(plane).fill(0);
        }
        chunk.set_pts(Some(i * i64::from(audio.frame_size())));
        audio.send_frame(&chunk).unwrap();
        drain(&mut |p| audio.receive_packet(p).is_ok(), &mut packets);
    }
    packets
}

fn drain(receive: &mut impl FnMut(&mut Packet) -> bool, out: &mut Vec<Vec<u8>>) {
    let mut packet = Packet::empty();
    while receive(&mut packet) {
        out.push(packet.data().unwrap_or_default().to_vec());
    }
}
