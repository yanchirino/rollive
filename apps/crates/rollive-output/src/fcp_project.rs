use std::path::PathBuf;

use rollive_setup::FrameRate;

use crate::marker::Marker;

/// What the FCPXML timeline is built from: the program, its scene cuts and the ISO files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FcpProject {
    pub name: String,
    pub rate: FrameRate,
    pub width: u32,
    pub height: u32,
    pub duration_ms: i64,
    pub program: PathBuf,
    pub isos: Vec<(String, PathBuf)>,
    /// Program scene at each instant; every entry starts a new spine segment.
    pub cuts: Vec<Marker>,
    pub markers: Vec<Marker>,
}
