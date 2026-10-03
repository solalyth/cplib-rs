use std::{cell::UnsafeCell, ops::Index};

pub struct Compress<T: Ord>(UnsafeCell<(Vec<T>, bool)>);

impl<T: Ord> Compress<T> {
    pub fn new() -> Self {
        Self((vec![], false).into())
    }
    
    pub fn push(&mut self, x: T) {
        self.0.get_mut().0.push(x);
    }
}

impl<T: Ord> Index<&T> for &mut Compress<T> {
    type Output = usize;
    fn index(&self, x: &T) -> &Self::Output {
        unsafe {
            let v = &mut *self.0.get();
            if v.1 == false {
                v.0.sort_unstable(); v.0.dedup(); v.1 = true;
            }
            Box::leak(Box::new(v.0.binary_search(&x).unwrap()))
        }
    }
}
