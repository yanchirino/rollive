/// Where a stinger clip stands: `at_ms` into it, swapping the scenes at fraction `point`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StingerFrame {
    pub at_ms: u64,
    pub point: f32,
}
