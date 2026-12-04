use rollive_capture::AudioBuffer;

#[test]
fn drains_in_order_and_drops_oldest_when_full() {
    let buffer = AudioBuffer::new(1, 4, 1);
    buffer.push(&[0.1, 0.2, 0.3]);
    buffer.push(&[0.4, 0.5]);
    let block = buffer.drain();
    assert_eq!(block.samples, [0.2, 0.3, 0.4, 0.5]);
    assert_eq!((block.channels, block.sample_rate), (1, 4));
    assert_eq!(buffer.drain().samples.len(), 0);
}
