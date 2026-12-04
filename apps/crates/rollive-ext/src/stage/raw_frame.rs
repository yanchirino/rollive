use rollive_media::Frame;

use super::chain::Chain;

/// A source's picture before its extension filters, and the chain it last went through.
#[derive(Debug)]
pub struct RawFrame {
    pub frame: Frame,
    pub chain: Chain,
}
