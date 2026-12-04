use rollive_realtime::{raise_audio_thread_priority, raise_thread_priority};

#[test]
fn raising_a_thread_never_fails() {
    std::thread::spawn(raise_thread_priority).join().unwrap();
    std::thread::spawn(raise_audio_thread_priority)
        .join()
        .unwrap();
}
