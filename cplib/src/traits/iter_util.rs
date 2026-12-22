use std::ops::Add;

pub trait IterUtil: Iterator + Sized {
    fn vec(self) -> Vec<Self::Item> { self.collect() }
    fn count_if(self, f: impl FnMut(&Self::Item) -> bool) -> usize { self.filter(f).count() }
    fn summ(self) -> Self::Item where Self::Item: Add<Output = Self::Item> + Default {
        self.fold(Default::default(), Add::add)
    }
}

impl<I: Iterator> IterUtil for I {}
