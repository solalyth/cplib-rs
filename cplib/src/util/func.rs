static mut A: usize = 0;

pub fn id() -> usize {
    unsafe { A += 1; A-1 }
}




// static mut X: u64 = 0;

// pub fn rng_reset() {
//     unsafe {
//         use std::time::{SystemTime, UNIX_EPOCH};
//         X = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos() as u64 | 1;
//     }
// }

// pub fn rng_u64() -> u64 {
//     unsafe {
//         X ^= X << 13;
//         X ^= X >> 17;
//         X ^= X << 5;
//         X-1
//     }
// }

// pub fn rng_us() -> usize { rng_u64() as usize }
