static mut ID: usize = 0;
pub fn id() -> usize { unsafe { ID += 1; ID-1 } }
pub fn id_reset() { unsafe { ID = 0; } }
