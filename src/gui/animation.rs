use std::time::{Duration, Instant};

/// タイルアニメーションの状態
#[derive(Clone)]
pub struct TileAnimation {
    pub tile_value: u8,
    pub from_idx: usize,
    pub to_idx: usize,
    pub start_time: Instant,
    pub duration: Duration,
}

impl TileAnimation {
    #[allow(dead_code)]
    pub fn new(tile_value: u8, from_idx: usize, to_idx: usize, duration: Duration) -> Self {
        Self {
            tile_value,
            from_idx,
            to_idx,
            start_time: Instant::now(),
            duration,
        }
    }
}
