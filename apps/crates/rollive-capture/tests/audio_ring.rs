use rollive_capture::audio_ring;

#[test]
fn drains_in_order_and_drops_what_does_not_fit() {
    let (mut writer, mut reader) = audio_ring(2, 1);
    writer.push([0.1, 0.2, 0.3, 0.4]);
    assert_eq!(writer.queued(), 2);
    writer.push([0.5, 0.6]);
    let block = reader.drain();
    assert_eq!(block.samples, [0.1, 0.2, 0.3, 0.4]);
    assert_eq!((block.channels, block.sample_rate), (2, 2));
    assert_eq!(writer.queued(), 0);
    assert_eq!(reader.drain().samples.len(), 0);
}

#[test]
fn fills_stereo_mono_and_wide_outputs_then_silence_across_the_wrap() {
    let (mut writer, mut reader) = audio_ring(3, 1);
    writer.push([9.0; 4]);
    reader.drain();
    writer.push([0.2, 0.4, 0.6, 0.8]);
    let mut wide = [9.0; 6];
    reader.fill(&mut wide, 3);
    assert_eq!(wide, [0.2, 0.4, 0.0, 0.6, 0.8, 0.0]);
    writer.push([0.2, 0.4]);
    let mut mono = [9.0; 2];
    reader.fill(&mut mono, 1);
    assert!((mono[0] - 0.3).abs() < 1e-6);
    assert_eq!(mono[1], 0.0);
}
