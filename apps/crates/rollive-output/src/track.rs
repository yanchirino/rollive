/// Which elementary stream a packet belongs to; audio carries its track index.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Track {
    Video,
    Audio(usize),
}
