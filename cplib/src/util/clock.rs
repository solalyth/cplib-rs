//! 相対時間を取得するライブラリ

use std::{cell::Cell, time::Instant};

thread_local! {
    static T: Cell<Option<Instant>> = const { Cell::new(None) };
}

fn elapsed() -> std::time::Duration {
    T.with(|t| t.get().expect("Clock::start() not called").elapsed())
}

pub struct Clock;
impl Clock {
    pub fn start() { T.with(|t| t.set(Some(Instant::now()))); }
    pub fn get_ms() -> u128 { elapsed().as_millis() }
    pub fn get() -> f32 { elapsed().as_secs_f32() }
    pub fn wait(ms: u128) { while elapsed().as_millis() < ms {} }
    pub fn wait_panic(ms: u128, f: bool) {
        if f { return; }
        if !crate::cplib::LOCAL { Clock::wait(ms); }
        panic!("wait_panic({ms})");
    }
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_clock_basic() {
        Clock::start();
        assert!(Clock::get_ms() < 5000);
        assert!(Clock::get() < 5.0);
    }

    #[test]
    #[should_panic(expected = "Clock::start() not called")]
    fn test_clock_unstarted_panics() {
        let _ = Clock::get_ms();
    }
}
