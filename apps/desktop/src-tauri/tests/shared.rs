use rollive_desktop::shared::{AppEvent, PoolFeed, PoolTask, PoolWorker};
use rollive_output::{
    AudioCodec, AudioEncoderSettings, EncoderPool, OutputError, OutputRequest, PoolEvent,
};

const SAMPLE_RATE: u32 = 48_000;
const CHANNELS: u16 = 2;
const SECOND_OF_SAMPLES: usize = 48_000 * 2;

#[test]
fn app_events_keep_their_wire_names() {
    assert_eq!(AppEvent::SetupChanged.name(), "setup-changed");
    assert_eq!(AppEvent::MediaStatus.name(), "media-status");
}

#[derive(Debug, Default)]
struct Counter {
    packets: usize,
    messages: Vec<u32>,
}

impl PoolTask for Counter {
    type Message = u32;

    fn event(&mut self, event: PoolEvent) -> Result<(), OutputError> {
        if let PoolEvent::Packet(_) = event {
            self.packets += 1;
        }
        Ok(())
    }

    fn message(&mut self, message: u32) {
        self.messages.push(message);
    }
}

#[test]
fn a_pool_worker_reads_packets_and_messages_in_one_inbox_until_finished() {
    let pool = EncoderPool::default();
    let request = OutputRequest {
        video: None,
        audio: vec![AudioEncoderSettings {
            track: 0,
            kbps: 128,
            sample_rate: SAMPLE_RATE,
            channels: CHANNELS,
            codec: AudioCodec::Aac,
        }],
    };
    let worker = PoolWorker::spawn(&pool, &request, |feed: PoolFeed<u32>| {
        let mut task = Counter::default();
        feed.drive(&mut task).unwrap();
        let left = feed.leave().len();
        (task, left)
    })
    .unwrap();
    worker.send(1).unwrap();
    pool.push_audio(&[vec![0.0; SECOND_OF_SAMPLES]]);
    worker.send(2).unwrap();
    assert!(!worker.fallback() && !worker.is_stalled());
    let (task, left) = worker.finish().unwrap();
    assert_eq!(task.messages, vec![1, 2]);
    assert!(task.packets + left > 0);
    assert!(!pool.is_active());
}
