use rollive_output::{OutputError, PoolEvent};

/// The work of an output fed by the shared encoders.
pub trait PoolTask {
    type Message;

    /// Takes one packet or error from the encoders; an error return stops the worker.
    fn event(&mut self, event: PoolEvent) -> Result<(), OutputError>;

    fn message(&mut self, message: Self::Message);
}
