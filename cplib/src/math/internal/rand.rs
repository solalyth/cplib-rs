use std::cell::Cell;

thread_local! {
    static X: Cell<u64> = const { Cell::new(0) };
}

pub fn rng_u64() -> u64 {
    X.with(|cell| {
        let mut x = cell.get();
        if x == 0 {
            use std::time::{SystemTime, UNIX_EPOCH};
            x = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos() as u64 | 1;
        }
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        cell.set(x);
        x - 1
    })
}
pub fn rng_us() -> usize { rng_u64() as usize }



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rng_multithread_no_race() {
        let handles: Vec<_> = (0..4)
            .map(|_| std::thread::spawn(|| (0..1000).map(|_| rng_u64()).fold(0u64, u64::wrapping_add)))
            .collect();
        for h in handles {
            let _ = h.join().unwrap();
        }
    }
}
