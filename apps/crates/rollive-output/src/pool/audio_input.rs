use std::sync::Arc;

/// What an audio worker receives: where its first sample sits on the shared timeline, sent once
/// as it joins the pool, then blocks of interleaved samples. `Silence` stands in for that many
/// interleaved values skipped while the encoder was behind, keeping later blocks in place.
#[derive(Debug)]
pub enum AudioInput {
    Start(i64),
    Samples(Arc<Vec<f32>>),
    Silence(usize),
}
