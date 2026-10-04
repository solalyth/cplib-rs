//! 相対時間を取得するライブラリ

use std::time::Instant;

static mut T: Instant = unsafe {std::mem::zeroed()};

pub struct Clock;
impl Clock {
    pub fn start() { unsafe { T = Instant::now(); } }
    pub fn get_ms() -> u128 { unsafe{T}.elapsed().as_millis() }
    pub fn get() -> f32 { unsafe{T}.elapsed().as_secs_f32() }
    pub fn wait(ms: u128) { while unsafe{T}.elapsed().as_millis() < ms {} }
}
