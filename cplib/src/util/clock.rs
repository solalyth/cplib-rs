//! 相対時間を取得するライブラリ
//! 
//! require: [`crate::util::global`]

use crate::gl;
use std::time::Instant;

gl!(T: Instant);

pub struct Clock;

impl Clock {
    pub fn start() { gl!(T = Instant::now()); }
    pub fn get_ms() -> u128 { T.elapsed().as_millis() }
    pub fn get() -> f32 { T.elapsed().as_secs_f32() }
    pub fn wait(ms: u128) { while T.elapsed().as_millis() < ms {} panic!() }
}
